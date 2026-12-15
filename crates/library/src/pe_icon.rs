//! Changing the icon of a Windows program (a PE file) to one that looks like a Mac icon.
//!
//! Wine shows the icon inside a program as the program's Dock icon, and the icons of programs
//! from the 90s are small pictures of 256 colours that come out garbled there. This reads the
//! biggest icon of the program, draws it on a rounded tile with a soft shadow at 256x256 in 32
//! bits, and writes that as the program's icon: the picture goes in a new section at the end of
//! the file and the icon resource is pointed at it, so nothing else in the file moves.

use std::convert::TryInto;

const SIDE: usize = 256;

fn u16_at(d: &[u8], o: usize) -> Result<u16, String> {
    d.get(o..o + 2)
        .map(|b| u16::from_le_bytes(b.try_into().unwrap()))
        .ok_or_else(|| "the file ends too early".to_string())
}

fn u32_at(d: &[u8], o: usize) -> Result<u32, String> {
    d.get(o..o + 4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .ok_or_else(|| "the file ends too early".to_string())
}

fn put_u16(d: &mut [u8], o: usize, v: u16) -> Result<(), String> {
    d.get_mut(o..o + 2)
        .ok_or("the file ends too early")?
        .copy_from_slice(&v.to_le_bytes());
    Ok(())
}

fn put_u32(d: &mut [u8], o: usize, v: u32) -> Result<(), String> {
    d.get_mut(o..o + 4)
        .ok_or("the file ends too early")?
        .copy_from_slice(&v.to_le_bytes());
    Ok(())
}

fn align(n: usize, to: usize) -> usize {
    n.div_ceil(to) * to
}

struct Section {
    name: [u8; 8],
    va: usize,
    vsize: usize,
    raw_size: usize,
    raw_ptr: usize,
}

/// The parts of the headers that are needed.
struct Pe {
    /// File offset of the number of sections.
    count_at: usize,
    /// File offset of the section table.
    table_at: usize,
    sections: Vec<Section>,
    /// File offset of the optional header.
    opt: usize,
    /// The data directory entry of the resources: its RVA.
    resource_rva: usize,
    section_align: usize,
    file_align: usize,
    headers_size: usize,
}

impl Pe {
    fn parse(d: &[u8]) -> Result<Pe, String> {
        if d.get(..2) != Some(b"MZ") {
            return Err("not a Windows program".into());
        }
        let pe = u32_at(d, 0x3c)? as usize;
        if d.get(pe..pe + 4) != Some(b"PE\0\0") {
            return Err("not a Windows program".into());
        }
        let count_at = pe + 6;
        let count = u16_at(d, count_at)? as usize;
        let opt_size = u16_at(d, pe + 20)? as usize;
        let opt = pe + 24;
        let dirs = match u16_at(d, opt)? {
            0x10B => 96,
            0x20B => 112,
            _ => return Err("not a Windows program".into()),
        };
        let table_at = opt + opt_size;
        let mut sections = Vec::new();
        for i in 0..count {
            let o = table_at + 40 * i;
            sections.push(Section {
                name: d
                    .get(o..o + 8)
                    .and_then(|n| n.try_into().ok())
                    .ok_or("the file ends too early")?,
                vsize: u32_at(d, o + 8)? as usize,
                va: u32_at(d, o + 12)? as usize,
                raw_size: u32_at(d, o + 16)? as usize,
                raw_ptr: u32_at(d, o + 20)? as usize,
            });
        }
        Ok(Pe {
            count_at,
            table_at,
            sections,
            opt,
            resource_rva: u32_at(d, opt + dirs + 16)? as usize,
            section_align: u32_at(d, opt + 32)? as usize,
            file_align: u32_at(d, opt + 36)? as usize,
            headers_size: u32_at(d, opt + 60)? as usize,
        })
    }

    /// The place in the file of a relative virtual address.
    fn offset(&self, rva: usize) -> Result<usize, String> {
        self.sections
            .iter()
            .find(|s| rva >= s.va && rva < s.va + s.vsize.max(s.raw_size))
            .map(|s| rva - s.va + s.raw_ptr)
            .ok_or_else(|| "an address in the program is outside its sections".to_string())
    }
}

/// A leaf of the resource tree: where its entry (RVA of the data and size) is in the file.
struct Leaf {
    entry_at: usize,
}

/// The entries of a directory of resources: `(name or id, offset)`, the offset from the start of
/// the resources; its top bit says "a directory".
fn entries(d: &[u8], dir: usize) -> Result<Vec<(u32, u32)>, String> {
    let n = u16_at(d, dir + 12)? as usize + u16_at(d, dir + 14)? as usize;
    (0..n)
        .map(|i| Ok((u32_at(d, dir + 16 + 8 * i)?, u32_at(d, dir + 20 + 8 * i)?)))
        .collect()
}

/// The first leaf under resource `kind` with id `id` (any id when `None`): the first language.
fn find(d: &[u8], pe: &Pe, kind: u32, id: Option<u32>) -> Result<Option<(u32, Leaf)>, String> {
    let root = pe.offset(pe.resource_rva)?;
    let Some((_, kind_dir)) = entries(d, root)?.into_iter().find(|(n, _)| *n == kind) else {
        return Ok(None);
    };
    for (n, dir) in entries(d, root + (kind_dir & 0x7fff_ffff) as usize)? {
        if id.is_some_and(|want| want != n) {
            continue;
        }
        if dir & 0x8000_0000 == 0 {
            continue;
        }
        let langs = entries(d, root + (dir & 0x7fff_ffff) as usize)?;
        let Some((_, leaf)) = langs.first() else {
            continue;
        };
        return Ok(Some((
            n,
            Leaf {
                entry_at: root + *leaf as usize,
            },
        )));
    }
    Ok(None)
}

fn leaf_data<'a>(d: &'a [u8], pe: &Pe, leaf: &Leaf) -> Result<&'a [u8], String> {
    let rva = u32_at(d, leaf.entry_at)? as usize;
    let size = u32_at(d, leaf.entry_at + 4)? as usize;
    let at = pe.offset(rva)?;
    d.get(at..at + size)
        .ok_or_else(|| "a resource ends outside the file".to_string())
}

/// A picture of red, green, blue and alpha bytes, top row first.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

/// The most of a program that is read as a whole (the same as `pe_info`).
const MAX_READ: usize = 96 << 20;
/// The most of the resources that are read from a program that is too big to read whole.
const MAX_RESOURCES: usize = 64 << 20;
/// How many groups of icons, and how many icons of a group, are looked at.
const MAX_GROUPS: usize = 8;
const MAX_ENTRIES: usize = 16;
/// The biggest side of an icon that is decoded.
const MAX_SIDE: usize = 512;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// The leaves of the groups of icons (resource type 14), in directory order, first language of
/// each. At most `MAX_GROUPS`.
fn groups(d: &[u8], pe: &Pe) -> Result<Vec<Leaf>, String> {
    let root = pe.offset(pe.resource_rva)?;
    let Some((_, kind_dir)) = entries(d, root)?.into_iter().find(|(n, _)| *n == 14) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (_, dir) in entries(d, root + (kind_dir & 0x7fff_ffff) as usize)? {
        if out.len() == MAX_GROUPS {
            break;
        }
        if dir & 0x8000_0000 == 0 {
            continue;
        }
        let langs = entries(d, root + (dir & 0x7fff_ffff) as usize)?;
        if let Some((_, leaf)) = langs.first() {
            out.push(Leaf {
                entry_at: root + *leaf as usize,
            });
        }
    }
    Ok(out)
}

/// One icon of a group as its list says it: the size, the depth, the id of its resource.
struct Listed {
    side: usize,
    bits: usize,
    id: u32,
}

/// The icons that a group lists, the best first: the biggest, and of the same size the deepest.
/// The list is trusted for the order only; what an icon is comes from its own bytes.
fn listed(group: &[u8]) -> Vec<Listed> {
    let count = u16_at(group, 4).unwrap_or(0) as usize;
    let mut out: Vec<Listed> = (0..count.min(64))
        .map_while(|i| {
            let e = 6 + 14 * i;
            let side = |o: usize| match group.get(e + o) {
                Some(0) => Some(256),
                Some(n) => Some(*n as usize),
                None => None,
            };
            Some(Listed {
                side: side(0)?.max(side(1)?),
                bits: u16_at(group, e + 6).ok()? as usize,
                id: u16_at(group, e + 12).ok()? as u32,
            })
        })
        .collect();
    out.sort_by(|a, b| b.side.cmp(&a.side).then(b.bits.cmp(&a.bits)));
    out.truncate(MAX_ENTRIES);
    out
}

/// An icon that is stored as a PNG file (the form of the big icons since Vista).
fn decode_png(data: &[u8]) -> Result<Image, String> {
    let mut decoder = png::Decoder::new(data);
    decoder.set_limits(png::Limits { bytes: 4 << 20 });
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let (w, h) = (reader.info().width as usize, reader.info().height as usize);
    if !(1..=MAX_SIDE).contains(&w) || !(1..=MAX_SIDE).contains(&h) {
        return Err("an icon of a size that is not handled".into());
    }
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let px = &buf[..frame.buffer_size()];
    let rgba: Vec<u8> = match frame.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => px
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("an icon in a format that is not handled".into()),
    };
    if rgba.len() != w * h * 4 {
        return Err("an icon that is cut short".into());
    }
    Ok(Image { w, h, rgba })
}

/// The picture that the program shows as its icon: the first group that has an icon that can be
/// read, and in it the biggest such icon (of the same size, the deepest). An icon that does not
/// decode, or that shows nothing at all, is passed over for the next.
fn extract_image(d: &[u8]) -> Result<Image, String> {
    let pe = Pe::parse(d)?;
    let groups = groups(d, &pe)?;
    if groups.is_empty() {
        return Err("the program has no icon".into());
    }
    let mut last = "the program has no icon that can be read".to_string();
    for group in &groups {
        let Ok(list) = leaf_data(d, &pe, group) else {
            continue;
        };
        for icon in listed(list) {
            let one = find(d, &pe, 3, Some(icon.id))
                .and_then(|f| f.ok_or_else(|| "an icon is missing".to_string()))
                .and_then(|(_, leaf)| leaf_data(d, &pe, &leaf))
                .and_then(|data| {
                    if data.starts_with(PNG_SIGNATURE) {
                        decode_png(data)
                    } else {
                        decode_icon(data)
                    }
                });
            match one {
                Ok(img) if img.rgba.as_chunks::<4>().0.iter().any(|p| p[3] != 0) => return Ok(img),
                Ok(_) => last = "the icon of the program shows nothing".into(),
                Err(e) => last = e,
            }
        }
    }
    Err(last)
}

/// The icon of the program in `exe` as a picture of its own size, read only (nothing is run or
/// written). Programs over 96 MB are refused: see [`resource_window`] for those. Never panics on
/// a file that is damaged or made to hurt: the answer is an error.
pub fn extract_icon(exe: &[u8]) -> Result<Image, String> {
    if exe.len() > MAX_READ {
        return Err("the program is too big to be read as a whole".into());
    }
    extract_image(exe)
}

/// Whether the icon of the program is the one that this app wrote (see `replace_icon`): a section
/// of its own called `.icon`, and a first group that holds that one 256 by 256 icon of 32 bits.
pub fn is_app_patched(exe: &[u8]) -> bool {
    let Ok(pe) = Pe::parse(exe) else {
        return false;
    };
    if !pe.sections.iter().any(|s| s.name == *b".icon\0\0\0") {
        return false;
    }
    let Ok(groups) = groups(exe, &pe) else {
        return false;
    };
    groups
        .first()
        .and_then(|g| leaf_data(exe, &pe, g).ok())
        .is_some_and(|g| {
            u16_at(g, 4) == Ok(1) && g.get(6..8) == Some(&[0, 0]) && u16_at(g, 12) == Ok(32)
        })
}

/// Where the resources are in a program of which only the start (`head`, the headers) is at
/// hand: the place in the file and the length to read.
pub fn resource_window(head: &[u8]) -> Result<(u64, usize), String> {
    let pe = Pe::parse(head)?;
    let s = pe
        .sections
        .iter()
        .find(|s| pe.resource_rva >= s.va && pe.resource_rva < s.va + s.vsize.max(s.raw_size))
        .ok_or("the program has no resources")?;
    Ok((s.raw_ptr as u64, s.raw_size.min(MAX_RESOURCES)))
}

/// A small program made of the headers `head` and the resources `rsrc` (read from the place that
/// [`resource_window`] gave) and nothing else: [`extract_icon`] reads the icon of it, which is
/// the icon of a program that is too big to be read as a whole.
pub fn compact_resources(head: &[u8], rsrc: &[u8]) -> Result<Vec<u8>, String> {
    let pe = Pe::parse(head)?;
    let (at, _) = resource_window(head)?;
    let which = pe
        .sections
        .iter()
        .position(|s| s.raw_ptr as u64 == at)
        .ok_or("the program has no resources")?;
    let keep = align(
        (pe.table_at + 40 * pe.sections.len()).max(pe.headers_size),
        0x200,
    )
    .min(head.len());
    let keep = align(keep, 0x200);
    let mut out = head[..keep.min(head.len())].to_vec();
    out.resize(keep, 0);
    for i in 0..pe.sections.len() {
        let o = pe.table_at + 40 * i;
        if i == which {
            put_u32(&mut out, o + 16, rsrc.len() as u32)?;
            put_u32(&mut out, o + 20, keep as u32)?;
        } else {
            // nothing else is there: no address leads into it
            put_u32(&mut out, o + 8, 0)?;
            put_u32(&mut out, o + 16, 0)?;
            put_u32(&mut out, o + 20, 0)?;
        }
    }
    out.extend_from_slice(rsrc);
    Ok(out)
}

/// An icon as stored in a program: a bitmap with no file header, twice as high as the picture
/// (the lower half is the mask of what is see-through).
fn decode_icon(data: &[u8]) -> Result<Image, String> {
    let head = u32_at(data, 0)? as usize;
    let w = u32_at(data, 4)? as usize;
    let h2 = u32_at(data, 8)? as usize;
    let bits = u16_at(data, 14)? as usize;
    let used = u32_at(data, 32)? as usize;
    if head < 40
        || !(1..=MAX_SIDE).contains(&w)
        || !(2..=2 * MAX_SIDE).contains(&h2)
        || u32_at(data, 16)? != 0
    {
        return Err("an icon in a format that is not handled".into());
    }
    let h = h2 / 2;
    let colors = if bits <= 8 {
        if used == 0 {
            1 << bits
        } else {
            used
        }
    } else {
        0
    };
    let palette = head;
    let pixels = palette + colors * 4;
    let stride = align(w * bits, 32) / 8;
    let mask_at = pixels + stride * h;
    let mask_stride = align(w, 32) / 8;
    let at = |o: usize| {
        data.get(o)
            .copied()
            .ok_or_else(|| "an icon ends too early".to_string())
    };
    let hole = |x: usize, y: usize| -> Result<bool, String> {
        Ok(at(mask_at + mask_stride * (h - 1 - y) + x / 8)? & (0x80 >> (x % 8)) != 0)
    };
    let mut rgba = vec![0u8; w * h * 4];
    let mut any_alpha = false;
    for y in 0..h {
        let row = pixels + stride * (h - 1 - y);
        for x in 0..w {
            let (b, g, r, a) = match bits {
                1 | 4 | 8 => {
                    let bit = x * bits;
                    let byte = at(row + bit / 8)? as usize;
                    let idx = (byte >> (8 - bits - bit % 8)) & ((1 << bits) - 1);
                    let p = palette + 4 * idx;
                    (at(p)?, at(p + 1)?, at(p + 2)?, 255)
                }
                24 => (
                    at(row + 3 * x)?,
                    at(row + 3 * x + 1)?,
                    at(row + 3 * x + 2)?,
                    255,
                ),
                32 => (
                    at(row + 4 * x)?,
                    at(row + 4 * x + 1)?,
                    at(row + 4 * x + 2)?,
                    at(row + 4 * x + 3)?,
                ),
                _ => return Err("an icon in a format that is not handled".into()),
            };
            any_alpha |= bits == 32 && a != 0;
            let o = (y * w + x) * 4;
            rgba[o..o + 4].copy_from_slice(&[r, g, b, a]);
        }
    }
    // as Windows does: the alpha of a 32 bit icon says what is see-through, unless it is zero
    // everywhere (an old icon in 32 bits), then the mask does
    if !(bits == 32 && any_alpha) {
        for y in 0..h {
            for x in 0..w {
                rgba[(y * w + x) * 4 + 3] = if hole(x, y)? { 0 } else { 255 };
            }
        }
    }
    Ok(Image { w, h, rgba })
}

/// The colour of `img` at a place given in pixels (between the pixels: blended), premultiplied.
fn sample(img: &Image, x: f32, y: f32) -> [f32; 4] {
    let (x, y) = (x - 0.5, y - 0.5);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let px = |ix: f32, iy: f32| {
        let ix = (ix.max(0.0) as usize).min(img.w - 1);
        let iy = (iy.max(0.0) as usize).min(img.h - 1);
        let o = (iy * img.w + ix) * 4;
        let a = img.rgba[o + 3] as f32 / 255.0;
        [
            img.rgba[o] as f32 * a,
            img.rgba[o + 1] as f32 * a,
            img.rgba[o + 2] as f32 * a,
            a * 255.0,
        ]
    };
    let (a, b, c, d) = (
        px(x0, y0),
        px(x0 + 1.0, y0),
        px(x0, y0 + 1.0),
        px(x0 + 1.0, y0 + 1.0),
    );
    let mut out = [0.0; 4];
    for i in 0..4 {
        let top = a[i] * (1.0 - fx) + b[i] * fx;
        let bottom = c[i] * (1.0 - fx) + d[i] * fx;
        out[i] = top * (1.0 - fy) + bottom * fy;
    }
    out
}

/// How far `(x, y)` is outside a rounded square (negative: inside), in pixels.
fn rounded_distance(x: f32, y: f32, half: f32, radius: f32) -> f32 {
    let (qx, qy) = (x.abs() - (half - radius), y.abs() - (half - radius));
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

/// The icon drawn as a Mac icon: a rounded dark tile with a soft shadow, the picture on it,
/// 256x256, blue/green/red/alpha bytes with the top row first.
fn mac_tile(src: &Image) -> Vec<u8> {
    let c = SIDE as f32 / 2.0;
    let (half, radius) = (c * 0.805, c * 0.805 * 0.45);
    let art = c * 1.2;
    let mut out = vec![0u8; SIDE * SIDE * 4];
    for py in 0..SIDE {
        for px in 0..SIDE {
            let (x, y) = (px as f32 + 0.5 - c, py as f32 + 0.5 - c);
            // the shadow: the tile moved down, spread out
            let shadow_d = rounded_distance(x, y - c * 0.035, half, radius);
            let shadow = (1.0 - (shadow_d / (c * 0.07)).clamp(0.0, 1.0)).powi(2) * 0.38;
            // the tile
            let d = rounded_distance(x, y, half, radius);
            let cover = (0.5 - d).clamp(0.0, 1.0);
            let t = ((y + half) / (2.0 * half)).clamp(0.0, 1.0);
            let tile = [
                0x4a as f32 * (1.0 - t) + 0x15 as f32 * t,
                0x4e as f32 * (1.0 - t) + 0x17 as f32 * t,
                0x5a as f32 * (1.0 - t) + 0x1d as f32 * t,
            ];
            // the picture, centred, smoothed
            let (u, v) = (
                (x + art / 2.0) / art * src.w as f32,
                (y + art / 2.0) / art * src.h as f32,
            );
            let inside = u >= 0.0 && v >= 0.0 && u < src.w as f32 && v < src.h as f32;
            let s = if inside { sample(src, u, v) } else { [0.0; 4] };
            let sa = s[3] / 255.0;
            // premultiplied: picture over tile over shadow
            let mut rgb = [0.0f32; 3];
            for i in 0..3 {
                let over_tile = s[i] + tile[i] * (1.0 - sa);
                rgb[i] = over_tile * cover;
            }
            let alpha = cover + shadow * (1.0 - cover);
            // the shadow is black, so it only lowers the colours that show through
            let o = (py * SIDE + px) * 4;
            let a = alpha.clamp(0.0, 1.0);
            if a > 0.0 {
                out[o] = (rgb[2] / a).clamp(0.0, 255.0) as u8;
                out[o + 1] = (rgb[1] / a).clamp(0.0, 255.0) as u8;
                out[o + 2] = (rgb[0] / a).clamp(0.0, 255.0) as u8;
            }
            out[o + 3] = (a * 255.0).round() as u8;
        }
    }
    out
}

/// The 256x256 icon as a bitmap of an icon resource: the header, the rows from the bottom up,
/// and a mask that hides nothing (the alpha says what is see-through).
fn icon_bitmap(bgra: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(40 + bgra.len() + SIDE * SIDE / 8);
    for v in [40u32, SIDE as u32, (SIDE * 2) as u32] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in (0..SIDE).rev() {
        out.extend_from_slice(&bgra[y * SIDE * 4..(y + 1) * SIDE * 4]);
    }
    out.extend_from_slice(&vec![0u8; SIDE * SIDE / 8]);
    out
}

/// Add a section with `data` at the end of the file (and of the image), readable and nothing
/// else. Gives its relative virtual address. Nothing that is already in the file moves.
fn append_section(exe: &mut Vec<u8>, pe: &Pe, name: &[u8], data: &[u8]) -> Result<usize, String> {
    let last = pe.sections.last().ok_or("the program has no sections")?;
    if pe.table_at + 40 * (pe.sections.len() + 1)
        > pe.headers_size.min(
            pe.sections
                .iter()
                .map(|s| s.raw_ptr)
                .min()
                .unwrap_or(usize::MAX),
        )
    {
        return Err("there is no room for a section in the headers".into());
    }
    let va = align(last.va + last.vsize.max(last.raw_size), pe.section_align);
    let raw_ptr = align(exe.len(), pe.file_align);
    let raw_size = align(data.len(), pe.file_align);
    exe.resize(raw_ptr, 0);
    exe.extend_from_slice(data);
    exe.resize(raw_ptr + raw_size, 0);

    let header = pe.table_at + 40 * pe.sections.len();
    exe[header..header + 40].fill(0);
    exe[header..header + name.len().min(8)].copy_from_slice(&name[..name.len().min(8)]);
    put_u32(exe, header + 8, data.len() as u32)?;
    put_u32(exe, header + 12, va as u32)?;
    put_u32(exe, header + 16, raw_size as u32)?;
    put_u32(exe, header + 20, raw_ptr as u32)?;
    put_u32(exe, header + 36, 0x4000_0040)?; // initialized data, readable
    put_u16(exe, pe.count_at, pe.sections.len() as u16 + 1)?;
    put_u32(
        exe,
        pe.opt + 56,
        align(va + data.len(), pe.section_align) as u32,
    )?; // size of image
    put_u32(exe, pe.opt + 64, 0)?; // no checksum
    Ok(va)
}

/// Change the title of the window of a program that names it with a push of the address of a
/// text, such as `push "Road Rash"` before the call that makes its window: the text `old` (found
/// once as a whole text, and pushed from exactly one place) is replaced by `new` in a section of
/// its own, and the push points there. For programs of 32 bits whose address cannot change by
/// more than the image (the push is in the list of addresses that Windows corrects).
pub fn set_window_title(exe: &mut Vec<u8>, old: &str, new: &[u8]) -> Result<(), String> {
    let pe = Pe::parse(exe)?;
    let image_base = u32_at(exe, pe.opt + 28)? as usize;
    let mut needle = old.as_bytes().to_vec();
    needle.push(0);
    let mut pushes = Vec::new();
    for at in (1..exe.len().saturating_sub(needle.len()))
        .filter(|&i| exe[i - 1] == 0 && exe[i..i + needle.len()] == needle[..])
    {
        // where the text is in memory
        let Some(section) = pe
            .sections
            .iter()
            .find(|s| at >= s.raw_ptr && at < s.raw_ptr + s.raw_size)
        else {
            continue;
        };
        let address = (image_base + section.va + at - section.raw_ptr) as u32;
        let mut push = vec![0x68];
        push.extend_from_slice(&address.to_le_bytes());
        pushes.extend(
            (0..exe.len().saturating_sub(5))
                .filter(|&i| exe[i..i + 5] == push[..])
                .collect::<Vec<_>>(),
        );
    }
    let [at] = pushes[..] else {
        return Err(format!(
            "the title is pushed from {} places, not one",
            pushes.len()
        ));
    };
    let mut text = new.to_vec();
    text.push(0);
    let va = append_section(exe, &pe, b".title", &text)?;
    put_u32(exe, at + 1, (image_base + va) as u32)
}

/// Give the program in `exe` the icon of its own biggest icon drawn as a Mac icon.
pub fn mac_style_icon(exe: &mut Vec<u8>) -> Result<(), String> {
    replace_icon(exe, |source| Ok(mac_tile(source)))
}

/// Give the program in `exe` the 256x256 picture `rgba` (red, green, blue, alpha bytes, top row
/// first) as its icon: an icon that is made for the purpose, such as the app's own with the badge
/// of a system.
pub fn set_icon(exe: &mut Vec<u8>, rgba: &[u8]) -> Result<(), String> {
    if rgba.len() != SIDE * SIDE * 4 {
        return Err("the icon must be 256 by 256 pixels".into());
    }
    let bgra: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[2], p[1], p[0], p[3]])
        .collect();
    replace_icon(exe, |_| Ok(bgra))
}

/// Write the icon that `draw` makes (from the program's biggest icon) as the program's icon.
fn replace_icon(
    exe: &mut Vec<u8>,
    draw: impl FnOnce(&Image) -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    let pe = Pe::parse(exe)?;
    let (_, group) = find(exe, &pe, 14, None)?.ok_or("the program has no icon")?;
    let at = {
        let rva = u32_at(exe, group.entry_at)? as usize;
        pe.offset(rva)?
    };
    let count = u16_at(exe, at + 4)? as usize;
    if count == 0 {
        return Err("the program has no icon".into());
    }
    // the id of the first icon (the one that is replaced); the picture comes from the best icon
    let first_id = u16_at(exe, at + 6 + 12)? as u32;
    let source = extract_image(exe)?;
    let (_, target) = find(exe, &pe, 3, Some(first_id))?.ok_or("an icon is missing")?;
    let bitmap = icon_bitmap(&draw(&source)?);

    // a new section at the end for the bitmap
    let va = append_section(exe, &pe, b".icon", &bitmap)?;

    // the icon resource points at it, and the list holds that one icon
    put_u32(exe, target.entry_at, va as u32)?;
    put_u32(exe, target.entry_at + 4, bitmap.len() as u32)?;
    put_u16(exe, at + 4, 1)?;
    let e = at + 6;
    exe[e..e + 4].copy_from_slice(&[0, 0, 0, 0]); // 256 x 256, no palette
    put_u16(exe, e + 4, 1)?; // planes
    put_u16(exe, e + 6, 32)?; // bits
    put_u32(exe, e + 8, bitmap.len() as u32)?;
    put_u16(exe, e + 12, first_id as u16)?;
    put_u32(exe, group.entry_at + 4, 20)?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A small program with one icon (2x2, 8 bits, a red pixel and three see-through ones) and
    /// the resource tree around it, laid out like a real one.
    pub(crate) fn program() -> Vec<u8> {
        let mut d = vec![0u8; 0x400];
        d[0..2].copy_from_slice(b"MZ");
        d[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        d[0x40..0x44].copy_from_slice(b"PE\0\0");
        d[0x46..0x48].copy_from_slice(&1u16.to_le_bytes()); // one section
        d[0x54..0x56].copy_from_slice(&0xE0u16.to_le_bytes());
        let opt = 0x58;
        d[opt..opt + 2].copy_from_slice(&0x10Bu16.to_le_bytes());
        d[opt + 32..opt + 36].copy_from_slice(&0x1000u32.to_le_bytes());
        d[opt + 36..opt + 40].copy_from_slice(&0x200u32.to_le_bytes());
        d[opt + 56..opt + 60].copy_from_slice(&0x2000u32.to_le_bytes());
        d[opt + 60..opt + 64].copy_from_slice(&0x200u32.to_le_bytes());
        d[opt + 96 + 16..opt + 96 + 20].copy_from_slice(&0x1000u32.to_le_bytes());
        let table = opt + 0xE0;
        d[table..table + 5].copy_from_slice(b".rsrc");
        for (o, v) in [(8, 0x200u32), (12, 0x1000), (16, 0x200), (20, 0x400)] {
            d[table + o..table + o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut r = vec![0u8; 0x200];
        let dir = |r: &mut Vec<u8>, at: usize, items: &[(u32, u32)]| {
            r[at + 14..at + 16].copy_from_slice(&(items.len() as u16).to_le_bytes());
            for (i, (n, o)) in items.iter().enumerate() {
                r[at + 16 + 8 * i..at + 20 + 8 * i].copy_from_slice(&n.to_le_bytes());
                r[at + 20 + 8 * i..at + 24 + 8 * i].copy_from_slice(&o.to_le_bytes());
            }
        };
        let sub = 0x8000_0000u32;
        dir(&mut r, 0x00, &[(3, sub | 0x30), (14, sub | 0x48)]); // types
        dir(&mut r, 0x30, &[(1, sub | 0x60)]); // icon ids
        dir(&mut r, 0x48, &[(7, sub | 0x78)]); // group ids
        dir(&mut r, 0x60, &[(1033, 0x90)]); // icon languages
        dir(&mut r, 0x78, &[(1033, 0xa0)]); // group languages
                                            // the data entries: RVA, size
        let icon_data = [
            40u32,
            2,
            4,
            0x0008_0001,
            0,
            0,
            0,
            0,
            0,
            0, // header (2 wide, 4 = 2 x 2 high)
        ];
        let mut bitmap = Vec::new();
        for v in icon_data {
            bitmap.extend_from_slice(&v.to_le_bytes());
        }
        bitmap[12..14].copy_from_slice(&1u16.to_le_bytes());
        bitmap[14..16].copy_from_slice(&8u16.to_le_bytes());
        bitmap[32..36].copy_from_slice(&2u32.to_le_bytes()); // two colours used
        bitmap.extend_from_slice(&[0, 0, 0, 0, 0, 0, 255, 0]); // black, red (b g r pad)
        bitmap.extend_from_slice(&[1, 0, 0, 0]); // the bottom row: a red pixel, a black one
        bitmap.extend_from_slice(&[0, 0, 0, 0]); // the top row
        bitmap.extend_from_slice(&[0x40, 0, 0, 0, 0xC0, 0, 0, 0]); // the mask: bottom, top rows
        let group_at = 0x100;
        let icon_at = 0x140;
        r[0x90..0x94].copy_from_slice(&(0x1000 + icon_at as u32).to_le_bytes());
        r[0x94..0x98].copy_from_slice(&(bitmap.len() as u32).to_le_bytes());
        r[0xa0..0xa4].copy_from_slice(&(0x1000 + group_at as u32).to_le_bytes());
        r[0xa4..0xa8].copy_from_slice(&26u32.to_le_bytes());
        r[group_at + 2..group_at + 4].copy_from_slice(&1u16.to_le_bytes()); // an icon list
        r[group_at + 4..group_at + 6].copy_from_slice(&1u16.to_le_bytes()); // one icon
        r[group_at + 6] = 2; // width
        r[group_at + 7] = 2;
        r[group_at + 10..group_at + 12].copy_from_slice(&1u16.to_le_bytes());
        r[group_at + 12..group_at + 14].copy_from_slice(&8u16.to_le_bytes());
        r[group_at + 14..group_at + 18].copy_from_slice(&(bitmap.len() as u32).to_le_bytes());
        r[group_at + 18..group_at + 20].copy_from_slice(&1u16.to_le_bytes()); // id 1
        r[icon_at..icon_at + bitmap.len()].copy_from_slice(&bitmap);
        d.extend_from_slice(&r);
        d
    }

    #[test]
    fn an_icon_of_a_program_is_read_with_its_colours_and_its_see_through_parts() {
        let exe = program();
        let pe = Pe::parse(&exe).unwrap();
        let (_, leaf) = find(&exe, &pe, 3, Some(1)).unwrap().unwrap();
        let img = decode_icon(leaf_data(&exe, &pe, &leaf).unwrap()).unwrap();
        assert_eq!((img.w, img.h), (2, 2));
        // the bottom-left pixel is colour 1 (red), the others are black; the mask hides
        // the bottom-right pixel
        let at = |x: usize, y: usize| &img.rgba[(y * 2 + x) * 4..(y * 2 + x) * 4 + 4];
        assert_eq!(at(0, 1), [255, 0, 0, 255]);
        assert_eq!(at(0, 0)[3], 0, "the mask of the top row hides the pixel");
    }

    #[test]
    fn the_mac_icon_is_drawn_round_with_a_shadow_and_the_picture_in_the_middle() {
        let img = Image {
            w: 2,
            h: 2,
            rgba: [255, 0, 0, 255].repeat(4),
        };
        let t = mac_tile(&img);
        let px = |x: usize, y: usize| &t[(y * SIDE + x) * 4..(y * SIDE + x) * 4 + 4];
        assert_eq!(px(0, 0)[3], 0, "the corner is clear");
        assert_eq!(px(128, 40)[3], 255, "the tile is solid");
        assert!(
            px(128, 128)[2] > 200 && px(128, 128)[0] < 60,
            "red picture (b g r a)"
        );
        let shadow = px(128, 128 + 110);
        assert!(
            shadow[3] > 0 && shadow[3] < 255,
            "a soft shadow under the tile"
        );
    }

    #[test]
    fn the_new_icon_is_a_256_pixel_bitmap_with_room_for_the_mask() {
        let b = icon_bitmap(&vec![7u8; SIDE * SIDE * 4]);
        assert_eq!(b.len(), 40 + SIDE * SIDE * 4 + SIDE * SIDE / 8);
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()), 512);
        assert_eq!(u16::from_le_bytes(b[14..16].try_into().unwrap()), 32);
    }

    #[test]
    fn a_program_gets_one_new_icon_in_a_new_section_and_nothing_else_moves() {
        let mut exe = program();
        let before = exe.clone();
        mac_style_icon(&mut exe).unwrap();
        let pe = Pe::parse(&exe).unwrap();
        assert_eq!(pe.sections.len(), 2);
        let new = &pe.sections[1];
        assert_eq!(new.va, 0x2000);
        assert_eq!(new.raw_ptr % 0x200, 0);
        assert_eq!(exe.len(), new.raw_ptr + new.raw_size);
        // the old part of the file is as it was, but for the headers and the two entries
        assert_eq!(&exe[0x400..0x400 + 0x90], &before[0x400..0x400 + 0x90]);
        // the icon resource points to the new bitmap, which is the new picture
        let (_, leaf) = find(&exe, &pe, 3, Some(1)).unwrap().unwrap();
        assert_eq!(u32_at(&exe, leaf.entry_at).unwrap() as usize, new.va);
        let data = leaf_data(&exe, &pe, &leaf).unwrap();
        let img = decode_icon(data).unwrap();
        assert_eq!((img.w, img.h), (SIDE, SIDE));
        // and the list has the one icon, 256 by 256 at 32 bits
        let (_, group) = find(&exe, &pe, 14, None).unwrap().unwrap();
        let g = pe
            .offset(u32_at(&exe, group.entry_at).unwrap() as usize)
            .unwrap();
        assert_eq!(u16_at(&exe, g + 4).unwrap(), 1);
        assert_eq!(&exe[g + 6..g + 8], [0, 0]);
        assert_eq!(u16_at(&exe, g + 12).unwrap(), 32);
    }

    #[test]
    fn what_is_not_a_program_or_has_no_icon_is_refused() {
        assert!(mac_style_icon(&mut b"hello".to_vec()).is_err());
        let mut exe = program();
        // no resources: the directory points at nothing
        exe[0x58 + 96 + 16..0x58 + 96 + 20].copy_from_slice(&0u32.to_le_bytes());
        assert!(mac_style_icon(&mut exe).is_err());
    }

    #[test]
    fn a_made_icon_replaces_the_programs_own() {
        let mut exe = program();
        let mut rgba = vec![0u8; SIDE * SIDE * 4];
        for p in rgba.as_chunks_mut::<4>().0 {
            p.copy_from_slice(&[10, 20, 30, 255]);
        }
        set_icon(&mut exe, &rgba).unwrap();
        let pe = Pe::parse(&exe).unwrap();
        let (_, leaf) = find(&exe, &pe, 3, Some(1)).unwrap().unwrap();
        let img = decode_icon(leaf_data(&exe, &pe, &leaf).unwrap()).unwrap();
        assert_eq!(
            &img.rgba[..4],
            [10, 20, 30, 255],
            "the colours keep their order"
        );
        assert!(set_icon(&mut program(), &[0; 4]).is_err());
    }

    /// A program of one section that holds a text and the code that pushes its address.
    fn program_with_title() -> Vec<u8> {
        let mut d = program();
        // one more section's worth of room is already in the headers; the data goes in the
        // resource section's file space (nothing reads it as resources here)
        let section_va = 0x1000usize;
        let at = 0x400 + 0x1c0; // in the file
        d[at..at + 10].copy_from_slice(b"Road Rash\0");
        d[at - 1] = 0;
        let address = (0x40_0000 + section_va + 0x1c0) as u32;
        d[0x400 + 0x1f0] = 0x68;
        d[0x400 + 0x1f1..0x400 + 0x1f5].copy_from_slice(&address.to_le_bytes());
        d[0x58 + 28..0x58 + 32].copy_from_slice(&0x40_0000u32.to_le_bytes());
        d
    }

    #[test]
    fn the_title_a_program_pushes_is_replaced_in_a_section_of_its_own() {
        let mut exe = program_with_title();
        set_window_title(&mut exe, "Road Rash", b"Road Rash \x97 Wine").unwrap();
        let pe = Pe::parse(&exe).unwrap();
        let new = pe.sections.last().unwrap();
        assert_eq!(new.va, 0x2000);
        let pushed = u32_at(&exe, 0x400 + 0x1f1).unwrap() as usize;
        assert_eq!(pushed, 0x40_0000 + new.va);
        assert_eq!(&exe[new.raw_ptr..new.raw_ptr + 16], b"Road Rash \x97 Wine");
        assert_eq!(exe[new.raw_ptr + 16], 0, "the text ends");
    }

    #[test]
    fn a_title_that_is_not_there_or_not_pushed_once_is_refused() {
        let mut exe = program_with_title();
        assert!(set_window_title(&mut exe, "Other", b"x").is_err());
        let mut twice = program_with_title();
        let address = (0x40_0000 + 0x1000 + 0x1c0) as u32;
        twice[0x400 + 0x1a0] = 0x68;
        twice[0x400 + 0x1a1..0x400 + 0x1a5].copy_from_slice(&address.to_le_bytes());
        assert!(set_window_title(&mut twice, "Road Rash", b"x").is_err());
    }

    /// With the real program of the game (`VURETRO_ROADRASH_EXE`), writing the result where
    /// `VURETRO_ICON_OUT` says: `cargo test -p vuretro-library the_real_program -- --ignored`.
    #[test]
    #[ignore]
    fn the_real_program_gets_its_icon() {
        let mut exe = std::fs::read(std::env::var("VURETRO_ROADRASH_EXE").unwrap()).unwrap();
        mac_style_icon(&mut exe).unwrap();
        std::fs::write(std::env::var("VURETRO_ICON_OUT").unwrap(), exe).unwrap();
    }
}

/// Programs made for the tests: any set of icon groups in a program of one resource section.
#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    /// A program with one 48 px icon of four colours: an icon that a tile can show (the 2 px
    /// icon of `tests::program` is under the 32 px minimum).
    pub(crate) fn usable_program() -> Vec<u8> {
        exe_with(&[vec![entry(
            48,
            48,
            24,
            dib_true(
                48,
                48,
                24,
                |x, y| match (x < 24, y < 24) {
                    (true, true) => [250, 0, 0, 255],
                    (false, true) => [0, 0, 250, 255],
                    (true, false) => [0, 250, 0, 255],
                    (false, false) => [240, 240, 0, 255],
                },
                |_, _| false,
            ),
        )]])
    }

    /// One icon of a group: what its list says (width and height bytes, 0 is 256, and the depth)
    /// and the bytes of its resource.
    pub(crate) struct Entry {
        pub w: u8,
        pub h: u8,
        pub bits: u16,
        pub data: Vec<u8>,
    }

    pub(crate) fn entry(w: usize, h: usize, bits: u16, data: Vec<u8>) -> Entry {
        Entry {
            w: (w % 256) as u8,
            h: (h % 256) as u8,
            bits,
            data,
        }
    }

    fn dib_head(w: usize, h: usize, bits: u16, colors: usize) -> Vec<u8> {
        let mut b = Vec::new();
        for v in [40u32, w as u32, (h * 2) as u32] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&bits.to_le_bytes());
        b.extend_from_slice(&[0; 4]); // no compression
        b.extend_from_slice(&[0; 12]);
        b.extend_from_slice(&(colors as u32).to_le_bytes());
        b.extend_from_slice(&[0; 4]);
        b
    }

    fn dib_mask(w: usize, h: usize, hole: &dyn Fn(usize, usize) -> bool) -> Vec<u8> {
        let stride = align(w, 32) / 8;
        let mut m = Vec::new();
        for y in (0..h).rev() {
            let mut row = vec![0u8; stride];
            for x in 0..w {
                if hole(x, y) {
                    row[x / 8] |= 0x80 >> (x % 8);
                }
            }
            m.extend(row);
        }
        m
    }

    /// An icon with a palette (4 or 8 bits): `idx` says the colour of each pixel.
    pub(crate) fn dib_pal(
        w: usize,
        h: usize,
        bits: u16,
        palette: &[[u8; 3]],
        idx: impl Fn(usize, usize) -> usize,
        hole: impl Fn(usize, usize) -> bool,
    ) -> Vec<u8> {
        let mut b = dib_head(w, h, bits, palette.len());
        for [r, g, bl] in palette {
            b.extend_from_slice(&[*bl, *g, *r, 0]);
        }
        let stride = align(w * bits as usize, 32) / 8;
        for y in (0..h).rev() {
            let mut row = vec![0u8; stride];
            for x in 0..w {
                let bit = x * bits as usize;
                row[bit / 8] |= (idx(x, y) as u8) << (8 - bits as usize - bit % 8);
            }
            b.extend(row);
        }
        b.extend(dib_mask(w, h, &hole));
        b
    }

    /// An icon of 24 or 32 bits: `px` gives red, green, blue and alpha (alpha is only stored in
    /// 32 bits).
    pub(crate) fn dib_true(
        w: usize,
        h: usize,
        bits: u16,
        px: impl Fn(usize, usize) -> [u8; 4],
        hole: impl Fn(usize, usize) -> bool,
    ) -> Vec<u8> {
        let mut b = dib_head(w, h, bits, 0);
        let stride = align(w * bits as usize, 32) / 8;
        for y in (0..h).rev() {
            let mut row = Vec::new();
            for x in 0..w {
                let [r, g, bl, a] = px(x, y);
                row.extend_from_slice(&[bl, g, r]);
                if bits == 32 {
                    row.push(a);
                }
            }
            row.resize(stride, 0);
            b.extend(row);
        }
        b.extend(dib_mask(w, h, &hole));
        b
    }

    /// A PNG file of an RGBA picture (an icon that is stored compressed).
    pub(crate) fn png_icon(w: usize, h: usize, rgba: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(rgba).unwrap();
        out
    }

    /// A program with these groups of icons (each a list of entries), in the resources.
    pub(crate) fn exe_with(groups: &[Vec<Entry>]) -> Vec<u8> {
        let icons: Vec<&Entry> = groups.iter().flatten().collect();
        let (n, g) = (icons.len(), groups.len());
        let types = if n + g == 0 { 0 } else { 2 };
        let icon_dir = 16 + 8 * types;
        let group_dir = icon_dir + 16 + 8 * n;
        let langs = group_dir + 16 + 8 * g;
        let datas = langs + 24 * (n + g);
        let blobs = align(datas + 16 * (n + g), 8);
        let mut blob_list: Vec<Vec<u8>> = icons.iter().map(|e| e.data.clone()).collect();
        let mut id = 0u16;
        for list in groups {
            let mut b = vec![0, 0, 1, 0];
            b.extend_from_slice(&(list.len() as u16).to_le_bytes());
            for e in list {
                id += 1;
                b.extend_from_slice(&[e.w, e.h, 0, 0, 1, 0]);
                b.extend_from_slice(&e.bits.to_le_bytes());
                b.extend_from_slice(&(e.data.len() as u32).to_le_bytes());
                b.extend_from_slice(&id.to_le_bytes());
            }
            blob_list.push(b);
        }
        let mut offsets = Vec::new();
        let mut at = blobs;
        for b in &blob_list {
            offsets.push(at);
            at = align(at + b.len(), 8);
        }
        let mut r = vec![0u8; at];
        let sub = 0x8000_0000u32;
        let dir = |r: &mut Vec<u8>, at: usize, items: &[(u32, u32)]| {
            r[at + 14..at + 16].copy_from_slice(&(items.len() as u16).to_le_bytes());
            for (i, (a, b)) in items.iter().enumerate() {
                r[at + 16 + 8 * i..at + 20 + 8 * i].copy_from_slice(&a.to_le_bytes());
                r[at + 20 + 8 * i..at + 24 + 8 * i].copy_from_slice(&b.to_le_bytes());
            }
        };
        if types > 0 {
            dir(
                &mut r,
                0,
                &[(3, sub | icon_dir as u32), (14, sub | group_dir as u32)],
            );
            let ids: Vec<(u32, u32)> = (0..n)
                .map(|i| (i as u32 + 1, sub | (langs + 24 * i) as u32))
                .collect();
            dir(&mut r, icon_dir, &ids);
            let gids: Vec<(u32, u32)> = (0..g)
                .map(|i| (i as u32 + 1, sub | (langs + 24 * (n + i)) as u32))
                .collect();
            dir(&mut r, group_dir, &gids);
        }
        for i in 0..n + g {
            dir(&mut r, langs + 24 * i, &[(1033, (datas + 16 * i) as u32)]);
            let e = datas + 16 * i;
            r[e..e + 4].copy_from_slice(&(0x1000 + offsets[i] as u32).to_le_bytes());
            r[e + 4..e + 8].copy_from_slice(&(blob_list[i].len() as u32).to_le_bytes());
            r[offsets[i]..offsets[i] + blob_list[i].len()].copy_from_slice(&blob_list[i]);
        }
        let raw = align(r.len(), 0x200);
        r.resize(raw, 0);

        let mut d = vec![0u8; 0x400];
        d[0..2].copy_from_slice(b"MZ");
        d[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        d[0x40..0x44].copy_from_slice(b"PE\0\0");
        d[0x46..0x48].copy_from_slice(&1u16.to_le_bytes());
        d[0x54..0x56].copy_from_slice(&0xE0u16.to_le_bytes());
        let opt = 0x58;
        d[opt..opt + 2].copy_from_slice(&0x10Bu16.to_le_bytes());
        d[opt + 32..opt + 36].copy_from_slice(&0x1000u32.to_le_bytes());
        d[opt + 36..opt + 40].copy_from_slice(&0x200u32.to_le_bytes());
        let image = align(0x1000 + raw, 0x1000) as u32;
        d[opt + 56..opt + 60].copy_from_slice(&image.to_le_bytes());
        d[opt + 60..opt + 64].copy_from_slice(&0x200u32.to_le_bytes());
        d[opt + 96 + 16..opt + 96 + 20].copy_from_slice(&0x1000u32.to_le_bytes());
        d[opt + 96 + 20..opt + 96 + 24].copy_from_slice(&(raw as u32).to_le_bytes());
        let table = opt + 0xE0;
        d[table..table + 5].copy_from_slice(b".rsrc");
        for (o, v) in [(8, raw as u32), (12, 0x1000), (16, raw as u32), (20, 0x400)] {
            d[table + o..table + o + 4].copy_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(&r);
        d
    }

    /// The picture of a flat colour with a given alpha, `w` by `h`.
    pub(crate) fn flat(w: usize, h: usize, c: [u8; 4]) -> Vec<u8> {
        c.repeat(w * h)
    }
}

#[cfg(test)]
mod extract_tests {
    use super::fixtures::*;
    use super::*;

    /// A 32 bit icon with alpha: a red disc on a see-through ground (corners clear).
    fn badge(n: usize) -> Vec<u8> {
        dib_true(
            n,
            n,
            32,
            |x, y| {
                let (dx, dy) = (
                    x as f32 + 0.5 - n as f32 / 2.0,
                    y as f32 + 0.5 - n as f32 / 2.0,
                );
                if dx * dx + dy * dy < (n as f32 / 2.0).powi(2) {
                    [200, 10, 20, 255]
                } else {
                    [0, 0, 0, 0]
                }
            },
            |_, _| false,
        )
    }

    fn solid24(n: usize, c: [u8; 3]) -> Vec<u8> {
        dib_true(n, n, 24, |_, _| [c[0], c[1], c[2], 255], |_, _| false)
    }

    /// A picture with some shape: the left half one colour, the right half another.
    fn halves(n: usize) -> Vec<u8> {
        dib_true(
            n,
            n,
            24,
            |x, _| {
                if x < n / 2 {
                    [250, 0, 0, 255]
                } else {
                    [0, 0, 250, 255]
                }
            },
            |_, _| false,
        )
    }

    fn at(img: &Image, x: usize, y: usize) -> [u8; 4] {
        img.rgba[(y * img.w + x) * 4..(y * img.w + x) * 4 + 4]
            .try_into()
            .unwrap()
    }

    #[test]
    fn the_icon_of_the_small_program_is_read_without_changing_it() {
        let exe = tests::program();
        let before = exe.clone();
        let img = extract_icon(&exe).unwrap();
        assert_eq!((img.w, img.h), (2, 2));
        assert_eq!(at(&img, 0, 1), [255, 0, 0, 255]);
        assert_eq!(at(&img, 0, 0)[3], 0, "the mask hides the pixel");
        assert_eq!(exe, before);
    }

    #[test]
    fn the_biggest_icon_of_the_group_is_taken() {
        let exe = exe_with(&[vec![
            entry(16, 16, 24, solid24(16, [1, 2, 3])),
            entry(48, 48, 24, halves(48)),
            entry(32, 32, 24, solid24(32, [4, 5, 6])),
        ]]);
        let img = extract_icon(&exe).unwrap();
        assert_eq!((img.w, img.h), (48, 48));
        assert_eq!(at(&img, 2, 2), [250, 0, 0, 255]);
        assert_eq!(at(&img, 40, 2), [0, 0, 250, 255]);
    }

    #[test]
    fn only_small_icons_give_the_biggest_of_them() {
        let exe = exe_with(&[vec![
            entry(16, 16, 24, halves(16)),
            entry(32, 32, 24, halves(32)),
        ]]);
        assert_eq!(extract_icon(&exe).unwrap().w, 32);
    }

    #[test]
    fn a_32_bit_icon_keeps_its_alpha_and_a_128_icon_is_the_normal_best() {
        // like BBCF: the biggest is 128 px, 32 bits, a round badge with clear corners
        let exe = exe_with(&[vec![
            entry(128, 128, 32, badge(128)),
            entry(48, 48, 32, badge(48)),
        ]]);
        let img = extract_icon(&exe).unwrap();
        assert_eq!((img.w, img.h), (128, 128));
        assert_eq!(at(&img, 0, 0)[3], 0, "the corner is clear");
        assert_eq!(at(&img, 64, 64), [200, 10, 20, 255]);
    }

    #[test]
    fn a_24_bit_icon_has_no_alpha_so_its_mask_says_what_is_clear() {
        // like GGST: 24 bits in every size, the corner hidden by the AND mask only
        let data = dib_true(32, 32, 24, |_, _| [9, 9, 9, 255], |x, y| x < 4 && y < 4);
        let exe = exe_with(&[vec![entry(32, 32, 24, data)]]);
        let img = extract_icon(&exe).unwrap();
        assert_eq!(at(&img, 1, 1)[3], 0);
        assert_eq!(at(&img, 10, 10), [9, 9, 9, 255]);
    }

    #[test]
    fn icons_with_a_palette_of_4_and_8_bits_are_read() {
        let pal = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [9, 9, 9]];
        let four = dib_pal(16, 16, 4, &pal, |x, _| x % 4, |_, _| false);
        let eight = dib_pal(32, 32, 8, &pal, |_, y| y % 4, |_, _| false);
        let exe = exe_with(&[vec![entry(16, 16, 4, four.clone())]]);
        let img = extract_icon(&exe).unwrap();
        assert_eq!(at(&img, 1, 0), [0, 255, 0, 255]);
        assert_eq!(at(&img, 2, 5), [0, 0, 255, 255]);
        let exe = exe_with(&[vec![entry(32, 32, 8, eight), entry(16, 16, 4, four)]]);
        let img = extract_icon(&exe).unwrap();
        assert_eq!((img.w, at(&img, 3, 2)), (32, [0, 0, 255, 255]));
    }

    #[test]
    fn a_png_entry_is_read_and_preferred_when_it_is_the_biggest() {
        // like NFS13: 256 px PNG with alpha, then 48, 32 and 16 px bitmaps
        let mut rgba = flat(256, 256, [10, 20, 30, 255]);
        rgba[..4].copy_from_slice(&[1, 2, 3, 0]);
        let exe = exe_with(&[vec![
            entry(256, 256, 32, png_icon(256, 256, &rgba)),
            entry(48, 48, 32, badge(48)),
            entry(32, 32, 32, badge(32)),
            entry(16, 16, 32, badge(16)),
        ]]);
        let img = extract_icon(&exe).unwrap();
        assert_eq!((img.w, img.h), (256, 256));
        assert_eq!(at(&img, 0, 0), [1, 2, 3, 0]);
        assert_eq!(at(&img, 100, 100), [10, 20, 30, 255]);
    }

    #[test]
    fn a_png_entry_that_is_corrupt_falls_back_to_the_next_best() {
        let mut bad = png_icon(256, 256, &flat(256, 256, [1, 1, 1, 255]));
        bad.truncate(bad.len() / 2);
        let exe = exe_with(&[vec![
            entry(256, 256, 32, bad),
            entry(48, 48, 24, halves(48)),
        ]]);
        assert_eq!(extract_icon(&exe).unwrap().w, 48);
    }

    #[test]
    fn a_bitmap_entry_that_is_cut_short_falls_back_to_the_next_best() {
        let mut cut = halves(64);
        cut.truncate(100);
        let exe = exe_with(&[vec![entry(64, 64, 24, cut), entry(32, 32, 24, halves(32))]]);
        assert_eq!(extract_icon(&exe).unwrap().w, 32);
    }

    #[test]
    fn at_the_same_size_the_deeper_icon_wins_and_a_clear_one_is_passed_over() {
        let clear = dib_true(32, 32, 32, |_, _| [5, 5, 5, 0], |_, _| true);
        let exe = exe_with(&[vec![
            entry(32, 32, 32, clear),
            entry(32, 32, 24, solid24(32, [7, 7, 7])),
        ]]);
        // the 32-bit one has nothing to show: the 24-bit one is taken
        assert_eq!(at(&extract_icon(&exe).unwrap(), 5, 5), [7, 7, 7, 255]);
    }

    #[test]
    fn the_first_group_wins_and_a_later_group_is_the_way_out_when_it_has_nothing_usable() {
        let both = exe_with(&[
            vec![entry(32, 32, 24, solid24(32, [1, 1, 1]))],
            vec![entry(128, 128, 32, badge(128))],
        ]);
        assert_eq!(
            extract_icon(&both).unwrap().w,
            32,
            "the first group, as Explorer"
        );
        let mut cut = halves(64);
        cut.truncate(60);
        let second = exe_with(&[
            vec![entry(64, 64, 24, cut)],
            vec![entry(48, 48, 32, badge(48))],
        ]);
        assert_eq!(extract_icon(&second).unwrap().w, 48);
    }

    #[test]
    fn no_icon_or_not_a_program_is_an_error_not_a_panic() {
        assert!(extract_icon(&exe_with(&[])).is_err());
        assert!(extract_icon(b"hello").is_err());
        assert!(extract_icon(&[]).is_err());
        assert!(extract_icon(b"MZ").is_err());
    }

    #[test]
    fn a_program_cut_at_any_length_never_panics() {
        let exe = exe_with(&[
            vec![entry(48, 48, 24, halves(48)), entry(16, 16, 32, badge(16))],
            vec![entry(
                32,
                32,
                32,
                png_icon(32, 32, &flat(32, 32, [5, 6, 7, 255])),
            )],
        ]);
        for n in (0..exe.len()).step_by(7).chain(0x380..0x480) {
            let _ = extract_icon(&exe[..n.min(exe.len())]);
        }
    }

    #[test]
    fn hostile_numbers_in_the_program_are_refused_quickly() {
        let big = |w: u32, h: u32| {
            let mut d = halves(8);
            d[4..8].copy_from_slice(&w.to_le_bytes());
            d[8..12].copy_from_slice(&h.to_le_bytes());
            d
        };
        for (w, h) in [
            (60000, 16),
            (8, 4_000_000_000),
            (0, 0),
            (u32::MAX, u32::MAX),
        ] {
            let exe = exe_with(&[vec![entry(8, 8, 24, big(w, h))]]);
            assert!(extract_icon(&exe).is_err());
        }
        // a PNG that says it is 60000 x 60000: refused before anything is allocated
        let mut p = png_icon(4, 4, &flat(4, 4, [1, 2, 3, 255]));
        p[16..20].copy_from_slice(&60000u32.to_be_bytes());
        p[20..24].copy_from_slice(&60000u32.to_be_bytes());
        let exe = exe_with(&[vec![entry(0, 0, 32, p)]]);
        assert!(extract_icon(&exe).is_err());
        // a group that claims 65535 icons while it holds three
        let mut exe = exe_with(&[vec![
            entry(32, 32, 24, halves(32)),
            entry(16, 16, 24, halves(16)),
        ]]);
        let list = exe
            .windows(6)
            .position(|w| w == [0, 0, 1, 0, 2, 0])
            .unwrap();
        exe[list + 4..list + 6].copy_from_slice(&u16::MAX.to_le_bytes());
        let _ = extract_icon(&exe); // an answer, not a panic or a stall
    }

    #[test]
    fn a_resource_directory_that_loops_or_points_outside_is_refused() {
        let mut exe = exe_with(&[vec![entry(32, 32, 24, halves(32))]]);
        // the root's second entry (the groups) points back at the root
        exe[0x400 + 16 + 8 + 4..0x400 + 16 + 8 + 8].copy_from_slice(&0x8000_0000u32.to_le_bytes());
        assert!(extract_icon(&exe).is_err());
        let mut far = exe_with(&[vec![entry(32, 32, 24, halves(32))]]);
        far[0x400 + 16 + 8 + 4..0x400 + 16 + 8 + 8].copy_from_slice(&0x8fff_ffffu32.to_le_bytes());
        assert!(extract_icon(&far).is_err());
    }

    #[test]
    fn a_file_over_the_read_cap_is_refused() {
        let big = vec![0u8; (96 << 20) + 1];
        assert!(extract_icon(&big).is_err());
    }

    #[test]
    fn the_program_that_the_app_patched_is_known_and_others_are_not() {
        let plain = tests::program();
        assert!(!is_app_patched(&plain));
        let mut patched = plain.clone();
        mac_style_icon(&mut patched).unwrap();
        assert!(is_app_patched(&patched));
        let png = exe_with(&[vec![entry(
            256,
            256,
            32,
            png_icon(256, 256, &flat(256, 256, [1, 2, 3, 255])),
        )]]);
        assert!(!is_app_patched(&png), "a 256 px icon alone is not the mark");
        assert!(!is_app_patched(b"nope"));
    }

    #[test]
    fn the_app_can_still_draw_an_icon_for_a_program_whose_best_icon_is_a_png() {
        let mut exe = exe_with(&[vec![
            entry(
                256,
                256,
                32,
                png_icon(256, 256, &flat(256, 256, [90, 80, 70, 255])),
            ),
            entry(48, 48, 24, halves(48)),
        ]]);
        mac_style_icon(&mut exe).unwrap();
        assert!(is_app_patched(&exe));
        assert_eq!(extract_icon(&exe).unwrap().w, SIDE);
    }

    #[test]
    fn a_program_too_big_to_read_is_read_through_its_headers_and_resources() {
        let exe = exe_with(&[vec![
            entry(48, 48, 24, halves(48)),
            entry(16, 16, 24, halves(16)),
        ]]);
        let (at, len) = resource_window(&exe[..0x400]).unwrap();
        assert_eq!(at, 0x400);
        let small = compact_resources(&exe[..0x400], &exe[at as usize..at as usize + len]).unwrap();
        assert!(small.len() <= exe.len());
        assert_eq!(extract_icon(&small).unwrap(), extract_icon(&exe).unwrap());
        assert!(resource_window(b"junk").is_err());
    }

    /// With the real programs of this machine, read only:
    /// `cargo test -p vuretro-library the_real_programs -- --ignored --nocapture`.
    /// The files are only read (never run, changed or copied); a missing one is skipped.
    #[test]
    #[ignore]
    fn the_real_programs_give_an_icon() {
        let home = std::env::var("HOME").unwrap();
        let base = format!("{home}/Library/Application Support/dev.vuvn.vuretro/native/pc");
        for rel in [
            "blazblue-centralfiction/prefix/drive_c/Program Files (x86)/BlazBlue Centralfiction/BBCF.exe",
            "nfs13/prefix/drive_c/Program Files (x86)/NFS13/NFS13.exe",
        ] {
            let path = std::path::Path::new(&base).join(rel);
            let Ok(bytes) = std::fs::read(&path) else {
                eprintln!("skipped, not readable: {}", path.display());
                continue;
            };
            let img = extract_icon(&bytes).unwrap();
            eprintln!("{rel}: {}x{} (patched: {})", img.w, img.h, is_app_patched(&bytes));
            assert!(img.w >= 16);
        }
    }
}
