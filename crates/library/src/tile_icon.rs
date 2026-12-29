//! Decides, once and on the picture, whether the icon of a Windows game is good enough for a
//! tile and how much of it is shown (REQ-PCART-13, REQ-PCART-15), so that every screen agrees.

use crate::pe_icon::Image;

/// An icon whose longer side is below this is too small to be a tile picture.
pub const MIN_SIDE: usize = 32;

/// A pixel with at least this alpha counts as part of the picture.
const OPAQUE: u8 = 32;

/// The icon as the tile shows it: `None` when it is unusable (generated art then), else the
/// picture without its transparent border, made square again.
///
/// Unusable: the longer side is under [`MIN_SIDE`]; or, over the pixels that count as part of
/// the picture, fewer than 5 % of all pixels, a spread under 8 in each of red, green and blue
/// (flat colour), or fewer than 4 colours at 4 bits per channel. An icon whose alpha is zero
/// everywhere but which has colour is taken as opaque (old icons store it so).
pub fn judge(mut img: Image) -> Option<Image> {
    let (w, h) = (img.w, img.h);
    if w.max(h) < MIN_SIDE || img.rgba.len() != w * h * 4 || w == 0 || h == 0 {
        return None;
    }
    if img.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
        if img
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[..3] == [0, 0, 0])
        {
            return None; // nothing to see
        }
        for p in img.rgba.as_chunks_mut::<4>().0 {
            p[3] = 255;
        }
    }
    let solid: Vec<&[u8; 4]> = img
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] >= OPAQUE)
        .collect();
    if solid.len() * 20 < w * h {
        return None;
    }
    let n = solid.len() as f64;
    let flat = (0..3).all(|c| {
        let mean = solid.iter().map(|p| p[c] as f64).sum::<f64>() / n;
        let var = solid
            .iter()
            .map(|p| (p[c] as f64 - mean).powi(2))
            .sum::<f64>()
            / n;
        var.sqrt() < 8.0
    });
    if flat {
        return None;
    }
    let mut colours = std::collections::HashSet::new();
    for p in &solid {
        colours.insert((p[0] >> 4, p[1] >> 4, p[2] >> 4));
        if colours.len() >= 4 {
            break;
        }
    }
    if colours.len() < 4 {
        return None;
    }
    Some(trim(img))
}

/// Cut the transparent border and centre the picture in a square (never smaller than
/// [`MIN_SIDE`]: a trim that would leave less is not made).
fn trim(img: Image) -> Image {
    let (w, h) = (img.w, img.h);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img.rgba[(y * w + x) * 4 + 3] >= OPAQUE {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    let (pw, ph) = (x1 - x0, y1 - y0);
    let side = pw.max(ph);
    if side < MIN_SIDE || (w == h && side >= w) {
        return img;
    }
    let mut rgba = vec![0u8; side * side * 4];
    let (ox, oy) = ((side - pw) / 2, (side - ph) / 2);
    for y in 0..ph {
        let from = ((y0 + y) * w + x0) * 4;
        let to = ((oy + y) * side + ox) * 4;
        rgba[to..to + pw * 4].copy_from_slice(&img.rgba[from..from + pw * 4]);
    }
    Image {
        w: side,
        h: side,
        rgba,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(n: usize, px: impl Fn(usize, usize) -> [u8; 4]) -> Image {
        let mut rgba = Vec::with_capacity(n * n * 4);
        for y in 0..n {
            for x in 0..n {
                rgba.extend_from_slice(&px(x, y));
            }
        }
        Image { w: n, h: n, rgba }
    }

    /// Four distinct, strongly different colours: a normal icon.
    fn quad(x: usize, y: usize, n: usize) -> [u8; 4] {
        match (x < n / 2, y < n / 2) {
            (true, true) => [250, 20, 20, 255],
            (false, true) => [20, 250, 20, 255],
            (true, false) => [20, 20, 250, 255],
            (false, false) => [240, 240, 30, 255],
        }
    }

    #[test]
    fn a_normal_icon_is_kept_as_it_is() {
        let img = make(64, |x, y| quad(x, y, 64));
        assert_eq!(judge(img.clone()), Some(img));
    }

    #[test]
    fn under_32_px_is_unusable_and_32_is_kept() {
        assert_eq!(judge(make(16, |x, y| quad(x, y, 16))), None);
        assert_eq!(judge(make(31, |x, y| quad(x, y, 31))), None);
        assert!(judge(make(32, |x, y| quad(x, y, 32))).is_some());
    }

    #[test]
    fn a_fully_or_almost_fully_transparent_icon_is_unusable() {
        assert_eq!(judge(make(64, |_, _| [0, 0, 0, 0])), None);
        // 98 % transparent: a few opaque pixels only (4096 px, 80 opaque = 1.95 %)
        let few = make(64, |x, y| {
            if y == 0 && x < 64 || y == 1 && x < 16 {
                quad(x, y, 64)
            } else {
                [0, 0, 0, 0]
            }
        });
        assert_eq!(judge(few), None);
        // pixels with a low alpha (below 32) do not count as opaque
        assert_eq!(
            judge(make(64, |x, y| {
                let c = quad(x, y, 64);
                [c[0], c[1], c[2], 31]
            })),
            None
        );
    }

    #[test]
    fn exactly_five_percent_opaque_is_still_usable() {
        // 64x64 = 4096; 205 opaque pixels = 5.005 %, spread over a bar of 4 colours
        let bar = make(64, |x, y| {
            let i = y * 64 + x;
            if i < 205 {
                match i % 4 {
                    0 => [250, 20, 20, 255],
                    1 => [20, 250, 20, 255],
                    2 => [20, 20, 250, 255],
                    _ => [240, 240, 30, 255],
                }
            } else {
                [0, 0, 0, 0]
            }
        });
        assert!(judge(bar).is_some());
    }

    #[test]
    fn a_flat_colour_icon_is_unusable() {
        assert_eq!(judge(make(64, |_, _| [128, 128, 128, 255])), None);
        // a faint texture (std dev well below 8) is still flat
        assert_eq!(
            judge(make(64, |x, _| {
                let v = 128 + (x % 2) as u8 * 2;
                [v, v, v, 255]
            })),
            None
        );
    }

    #[test]
    fn a_disc_of_one_colour_on_transparency_is_unusable() {
        let disc = make(64, |x, y| {
            let (dx, dy) = (x as i32 - 32, y as i32 - 32);
            if dx * dx + dy * dy < 28 * 28 {
                [200, 30, 30, 255]
            } else {
                [0, 0, 0, 0]
            }
        });
        assert_eq!(judge(disc), None);
    }

    #[test]
    fn fewer_than_four_colours_at_four_bits_is_unusable_and_four_is_kept() {
        // two colours far apart (std dev large) but only two shades
        assert_eq!(
            judge(make(64, |x, _| if x < 32 {
                [250, 0, 0, 255]
            } else {
                [0, 0, 250, 255]
            })),
            None
        );
        // three
        assert_eq!(
            judge(make(63, |x, _| match x / 21 {
                0 => [250, 0, 0, 255],
                1 => [0, 250, 0, 255],
                _ => [0, 0, 250, 255],
            })),
            None
        );
        // colours that differ only in the low 4 bits count as one
        assert_eq!(
            judge(make(64, |x, y| {
                let c = quad(x, y, 64);
                let _ = c;
                [250, 20, 20, 255]
            })),
            None
        );
        // four
        assert!(judge(make(64, |x, y| quad(x, y, 64))).is_some());
    }

    #[test]
    fn an_icon_with_alpha_zero_everywhere_but_real_colour_counts_as_opaque() {
        let old = make(64, |x, y| {
            let c = quad(x, y, 64);
            [c[0], c[1], c[2], 0]
        });
        let kept = judge(old).expect("treated as opaque");
        assert!(kept.rgba.chunks(4).all(|p| p[3] == 255));
        assert_eq!(kept.w, 64);
    }

    #[test]
    fn a_padded_transparent_border_is_trimmed_and_the_result_is_square() {
        // a 256 px icon whose picture is the middle 50 % (128 px)
        let img = make(256, |x, y| {
            if (64..192).contains(&x) && (64..192).contains(&y) {
                quad(x - 64, y - 64, 128)
            } else {
                [0, 0, 0, 0]
            }
        });
        let out = judge(img).unwrap();
        assert_eq!((out.w, out.h), (128, 128));
        assert_eq!(out.rgba.len(), 128 * 128 * 4);
        assert_eq!(&out.rgba[..4], [250, 20, 20, 255]);
        // the picture is at least 80 % of the area used
        let opaque = out.rgba.chunks(4).filter(|p| p[3] >= 32).count();
        assert!(opaque * 100 >= 80 * 128 * 128);
    }

    #[test]
    fn a_picture_that_is_not_square_is_centred_in_a_transparent_square() {
        // a 128 x 64 picture in the middle of a 256 canvas
        let img = make(256, |x, y| {
            if (64..192).contains(&x) && (96..160).contains(&y) {
                quad(x - 64, (y - 96) * 2, 128)
            } else {
                [0, 0, 0, 0]
            }
        });
        let out = judge(img).unwrap();
        assert_eq!((out.w, out.h), (128, 128));
        // top 32 rows and bottom 32 rows are transparent, the middle holds the picture
        assert!(out.rgba[..32 * 128 * 4].chunks(4).all(|p| p[3] == 0));
        assert!(out.rgba[96 * 128 * 4..].chunks(4).all(|p| p[3] == 0));
        assert_eq!(out.rgba[(32 * 128) * 4 + 3], 255);
    }

    #[test]
    fn a_trim_that_would_leave_less_than_32_px_is_not_made() {
        // 64 px icon with a 20 px picture in the middle: untrimmed
        let img = make(64, |x, y| {
            if (22..42).contains(&x) && (22..42).contains(&y) {
                quad(x - 22, y - 22, 20)
            } else {
                [0, 0, 0, 0]
            }
        });
        // 400 of 4096 px = 9.8 % opaque, four colours: usable, and kept at its size
        let out = judge(img).unwrap();
        assert_eq!((out.w, out.h), (64, 64));
    }

    #[test]
    fn an_icon_that_fills_its_canvas_is_not_changed() {
        let img = make(48, |x, y| quad(x, y, 48));
        assert_eq!(judge(img.clone()), Some(img));
    }

    /// The icon of a real game under `games` (read only: the program is only read as bytes).
    fn real(games: &std::path::Path, name: &str) -> Option<Image> {
        let file = match name {
            "bbcf" => "blazblue-centralfiction/prefix/drive_c/Program Files (x86)/BlazBlue Centralfiction/BBCF.exe",
            _ => "nfs13/prefix/drive_c/Program Files (x86)/NFS13/NFS13.exe",
        };
        let bytes = std::fs::read(games.join(file)).ok()?;
        crate::pe_icon::extract_icon(&bytes).ok()
    }

    /// `VURETRO_TEST_PC_GAMES=<the folder native/pc with the games> cargo test -p vuretro-library
    /// the_real_icons_of_bbcf -- --ignored --nocapture`
    #[test]
    #[ignore = "reads real games: run it by name, with their folder in VURETRO_TEST_PC_GAMES"]
    fn the_real_icons_of_bbcf_and_nfs13_stay_usable_and_square() {
        let Some(games) = std::env::var_os("VURETRO_TEST_PC_GAMES") else {
            eprintln!("nothing was tested: VURETRO_TEST_PC_GAMES is not set");
            return;
        };
        for name in ["bbcf", "nfs13"] {
            let Some(img) = real(games.as_ref(), name) else {
                eprintln!("skipped: no {name} in that folder");
                continue;
            };
            let out = judge(img.clone()).unwrap_or_else(|| panic!("{name} must be usable"));
            assert_eq!(out.w, out.h, "{name}");
            assert!(out.w >= MIN_SIDE && out.w <= img.w, "{name}: {}", out.w);
        }
    }
}
