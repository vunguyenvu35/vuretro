//! What a Windows program says about itself, read from its file without running it: whether it is
//! 32 or 64 bits, which of the graphics libraries it imports, and signs of a disc protection. Used
//! to suggest how to run a game and to tell the person what to expect.

use super::machine::Graphics;
use std::io::Read;
use std::path::Path;

/// The most of a program that is read (programs of games are a few megabytes).
const MAX_READ: u64 = 96 << 20;

/// What the headers of a program tell.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PeInfo {
    pub is_64bit: bool,
    /// The libraries it imports, lower case (`d3d9.dll`).
    pub imports: Vec<String>,
    /// The names of its sections.
    pub sections: Vec<String>,
}

/// How a game is suggested to be run, from what it imports. `None`: no suggestion.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Suggestion {
    pub window: Option<&'static str>,
    pub renderer: Option<&'static str>,
    /// The size of the window of the game (`WxH`), when the window is a virtual desktop.
    pub size: Option<&'static str>,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// Read the headers of a program (PE32 or PE32+). `None` when the bytes are not a program.
pub fn parse(bytes: &[u8]) -> Option<PeInfo> {
    if bytes.get(..2)? != b"MZ" {
        return None;
    }
    let pe = u32_at(bytes, 0x3c)? as usize;
    if bytes.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    let nsec = u16_at(bytes, pe + 6)? as usize;
    let opt_size = u16_at(bytes, pe + 20)? as usize;
    let opt = pe + 24;
    let is_64bit = match u16_at(bytes, opt)? {
        0x10b => false,
        0x20b => true,
        _ => return None,
    };
    if nsec > 96 {
        return None;
    }
    // the sections, to turn an address in memory into a place in the file
    let mut sections = Vec::new();
    let mut map = Vec::new();
    for i in 0..nsec {
        let at = opt + opt_size + i * 40;
        let name = bytes.get(at..at + 8)?;
        let end = name.iter().position(|&c| c == 0).unwrap_or(8);
        sections.push(String::from_utf8_lossy(&name[..end]).into_owned());
        let (vsize, va, rsize, raw) = (
            u32_at(bytes, at + 8)?,
            u32_at(bytes, at + 12)?,
            u32_at(bytes, at + 16)?,
            u32_at(bytes, at + 20)?,
        );
        map.push((va, vsize.max(rsize), raw));
    }
    let to_file = |rva: u32| {
        map.iter()
            .find(|(va, len, _)| rva >= *va && rva - *va < *len)
            .map(|(va, _, raw)| (rva - va + raw) as usize)
    };
    // the table of imports is the second of the data directories
    let dirs = opt + if is_64bit { 112 } else { 96 };
    let import_rva = u32_at(bytes, dirs + 8).unwrap_or(0);
    let mut imports = Vec::new();
    if let Some(mut at) = (import_rva != 0).then(|| to_file(import_rva)).flatten() {
        for _ in 0..512 {
            let name_rva = u32_at(bytes, at + 12)?;
            if name_rva == 0 {
                break;
            }
            if let Some(n) = to_file(name_rva) {
                let tail = bytes.get(n..)?;
                let len = tail.iter().take(260).position(|&c| c == 0).unwrap_or(0);
                imports.push(String::from_utf8_lossy(&tail[..len]).to_ascii_lowercase());
            }
            at += 20;
        }
    }
    Some(PeInfo {
        is_64bit,
        imports,
        sections,
    })
}

/// The program in a file (at most the first 96 MB of it); the bytes are returned too, for the
/// search of protection markers.
pub fn read(file: &Path) -> Result<(PeInfo, Vec<u8>), String> {
    let mut bytes = Vec::new();
    std::fs::File::open(file)
        .map_err(|e| format!("cannot open {}: {e}", file.display()))?
        .take(MAX_READ)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let info = parse(&bytes).ok_or("this is not a Windows program")?;
    Ok((info, bytes))
}

/// How to run a game, from the libraries it imports.
pub fn suggest(info: &PeInfo) -> Suggestion {
    let has = |names: &[&str]| info.imports.iter().any(|i| names.contains(&i.as_str()));
    if has(&["ddraw.dll"]) {
        // games that draw with DirectDraw: a window of their own, by cnc-ddraw
        Suggestion {
            window: Some("frame"),
            renderer: Some("wined3d"),
            ..Default::default()
        }
    } else if has(&["d3d12.dll"]) {
        // Direct3D 12: only D3DMetal (Apple chips) can draw it
        Suggestion {
            window: Some("zoom"),
            renderer: Some("d3dmetal"),
            ..Default::default()
        }
    } else if has(&["d3d10.dll", "d3d10core.dll", "d3d11.dll", "dxgi.dll"]) {
        Suggestion {
            window: Some("zoom"),
            renderer: Some("dxvk"),
            ..Default::default()
        }
    } else if has(&["d3d9.dll", "d3d8.dll"]) {
        Suggestion {
            window: Some("zoom"),
            renderer: Some("wined3d"),
            ..Default::default()
        }
    } else {
        Suggestion::default()
    }
}

/// What `suggest` says, changed to fit the computer. DXVK draws through MoltenVK, which the GPU of
/// an Apple chip supports; on a Mac with an AMD or Intel GPU it cannot make its Vulkan device
/// (`VK_ERROR_FEATURE_NOT_PRESENT`, no buffer robustness), so Wine's own `wined3d` is the one
/// that runs there. On an Apple chip, Direct3D 10/11 goes to DXMT instead of DXVK. Returns the note to tell the person, if the suggestion was changed.
pub fn fit_to(mut s: Suggestion, g: &Graphics, gptk_ready: bool) -> (Suggestion, Option<String>) {
    let mac_without_apple_gpu = cfg!(target_os = "macos") && !g.apple_silicon;
    let note = if s.renderer == Some("d3dmetal") && !(g.apple_silicon && gptk_ready) {
        // nothing else draws Direct3D 12: no choice is better than one that cannot start
        s.renderer = None;
        Some(if g.apple_silicon {
            "This game uses Direct3D 12, which needs Apple's Game Porting Toolkit: put its .dmg in \
             Downloads, or import it in the Advanced step, and choose D3DMetal."
        } else {
            "This game uses Direct3D 12, which needs a Mac with an Apple chip (D3DMetal); it will \
             probably not run on this computer."
        }
        .into())
    } else if s.renderer == Some("dxvk") && mac_without_apple_gpu {
        s.renderer = Some("wined3d");
        let gpu = if g.gpu.is_empty() {
            "this GPU"
        } else {
            g.gpu.as_str()
        };
        Some(format!(
            "The renderer is \"wined3d\": DXVK cannot run on {gpu} (MoltenVK lacks what it needs); \
             it would work on a Mac with an Apple chip."
        ))
    } else if s.renderer == Some("dxvk") && g.apple_silicon {
        // DXMT (Direct3D 10/11 straight to Metal) is made for Apple chips; its documentation says
        // both 32-bit and 64-bit programs work, so the program's size does not matter here
        s.renderer = Some("dxmt");
        // a game that opens a window as big as the whole display shows its picture stretched over
        // a Retina screen: a virtual desktop of a size that fits any Mac keeps it as it is
        s.window = Some("desktop");
        s.size = Some("1280x800");
        Some(
            "The renderer is \"dxmt\" (Direct3D 11 over Metal, for Apple chips) in a window of \
             1280 × 800; the engine of Sikarugir runs it."
                .into(),
        )
    } else {
        None
    };
    (s, note)
}

/// Words that a disc protection leaves in a program, and what to call it.
const MARKERS: [(&[u8], &str); 8] = [
    (b"SafeDisc", "SafeDisc"),
    (b"SIntf32", "a disc protection (SIntf)"),
    (b"SIntf16", "a disc protection (SIntf)"),
    (b"CmdLineExt", "a disc protection (CmdLineExt)"),
    (b"SecuROM", "SecuROM"),
    (b"securom", "SecuROM"),
    (b"StarForce", "StarForce"),
    (b"secdrv", "SecuROM"),
];

/// The sections that ordinary programs have.
const USUAL_SECTIONS: [&str; 17] = [
    ".text", ".rdata", ".data", ".idata", ".rsrc", ".reloc", ".pdata", ".edata", ".tls", ".bss",
    ".crt", ".didat", ".gfids", "code", "data", "bss", "text",
];

/// Signs that a program checks for the original disc: the names (each once) of what it carries.
/// Only signs: a program may carry the words and not use them, or be protected with none.
pub fn protection(bytes: &[u8], info: &PeInfo) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (needle, name) in MARKERS {
        if bytes.windows(needle.len()).any(|w| w == needle) && !found.iter().any(|f| f == name) {
            found.push(name.to_string());
        }
    }
    let odd: Vec<&String> = info
        .sections
        .iter()
        .filter(|s| !USUAL_SECTIONS.contains(&s.to_ascii_lowercase().as_str()))
        .collect();
    if !found.is_empty() && !odd.is_empty() {
        found.push(format!(
            "unusual sections ({})",
            odd.iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PE file made for a test: headers, the given sections (the first holds the imports, at
    /// address 0x1000 and place 0x400 in the file) and the given libraries imported.
    fn build_pe(is_64bit: bool, extra_sections: &[&str], imports: &[&str]) -> Vec<u8> {
        let opt_size: usize = if is_64bit { 240 } else { 224 };
        let mut b = vec![0u8; 0x1000];
        b[0..2].copy_from_slice(b"MZ");
        b[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        b[0x40..0x44].copy_from_slice(b"PE\0\0");
        let nsec = 1 + extra_sections.len();
        b[0x46..0x48].copy_from_slice(&(nsec as u16).to_le_bytes());
        b[0x54..0x56].copy_from_slice(&(opt_size as u16).to_le_bytes());
        let opt = 0x58;
        b[opt..opt + 2].copy_from_slice(&(if is_64bit { 0x20bu16 } else { 0x10b }).to_le_bytes());
        let dirs = opt + if is_64bit { 112 } else { 96 };
        b[dirs + 8..dirs + 12].copy_from_slice(&0x1000u32.to_le_bytes());
        let table = opt + opt_size;
        let section = |i: usize, name: &str, va: u32, raw: u32, size: u32, b: &mut Vec<u8>| {
            let at = table + i * 40;
            b[at..at + name.len()].copy_from_slice(name.as_bytes());
            b[at + 8..at + 12].copy_from_slice(&size.to_le_bytes());
            b[at + 12..at + 16].copy_from_slice(&va.to_le_bytes());
            b[at + 16..at + 20].copy_from_slice(&size.to_le_bytes());
            b[at + 20..at + 24].copy_from_slice(&raw.to_le_bytes());
        };
        section(0, ".idata", 0x1000, 0x400, 0x400, &mut b);
        for (i, name) in extra_sections.iter().enumerate() {
            section(i + 1, name, 0x2000 + 0x1000 * i as u32, 0, 0, &mut b);
        }
        let mut names_at = 0x400 + 20 * (imports.len() + 1);
        for (i, dll) in imports.iter().enumerate() {
            let rva = 0x1000 + (names_at - 0x400) as u32;
            b[0x400 + 20 * i + 12..0x400 + 20 * i + 16].copy_from_slice(&rva.to_le_bytes());
            b[names_at..names_at + dll.len()].copy_from_slice(dll.as_bytes());
            names_at += dll.len() + 1;
        }
        b
    }

    #[test]
    fn the_bits_the_sections_and_the_imports_are_read() {
        let pe = build_pe(false, &[".text", ".data"], &["KERNEL32.dll", "d3d9.dll"]);
        let info = parse(&pe).unwrap();
        assert!(!info.is_64bit);
        assert_eq!(info.imports, ["kernel32.dll", "d3d9.dll"]);
        assert_eq!(info.sections, [".idata", ".text", ".data"]);
        assert!(
            parse(&build_pe(true, &[], &["ddraw.dll"]))
                .unwrap()
                .is_64bit
        );
    }

    #[test]
    fn what_is_not_a_program_or_is_cut_short_is_none_and_never_a_panic() {
        assert!(parse(b"").is_none());
        assert!(parse(b"MZ").is_none());
        assert!(parse(b"just text, long enough to have a header in it ......").is_none());
        let pe = build_pe(false, &[".text"], &["d3d9.dll"]);
        for cut in [10, 0x44, 0x60, 0x200, 0x420] {
            let _ = parse(&pe[..cut]);
        }
    }

    #[test]
    fn how_to_run_a_game_follows_what_it_imports() {
        let of = |libs: &[&str]| suggest(&parse(&build_pe(false, &[], libs)).unwrap());
        assert_eq!(of(&["ddraw.dll", "d3d9.dll"]).window, Some("frame"));
        let d9 = of(&["d3d9.dll"]);
        assert_eq!((d9.window, d9.renderer), (Some("zoom"), Some("wined3d")));
        let d11 = of(&["d3d11.dll"]);
        assert_eq!((d11.window, d11.renderer), (Some("zoom"), Some("dxvk")));
        assert_eq!(of(&["kernel32.dll"]), Suggestion::default());
    }

    #[test]
    fn signs_of_disc_protection_are_named_once_and_ordinary_programs_have_none() {
        let plain = build_pe(false, &[".text", ".rsrc"], &["kernel32.dll"]);
        let info = parse(&plain).unwrap();
        assert!(protection(&plain, &info).is_empty());

        let mut guarded = build_pe(false, &[".text", ".ewckkg"], &["kernel32.dll"]);
        guarded.extend(b" SIntf32 SIntf16 CmdLineExt03.dll ");
        let info = parse(&guarded).unwrap();
        let found = protection(&guarded, &info);
        assert_eq!(found[0], "a disc protection (SIntf)");
        assert!(
            found.iter().filter(|f| f.contains("SIntf")).count() == 1,
            "each once"
        );
        assert!(found.iter().any(|f| f.contains("CmdLineExt")));
        assert!(
            found.last().unwrap().contains(".ewckkg"),
            "the odd section is told"
        );

        // odd sections alone are not a sign: many programs have them
        let odd_only = build_pe(false, &[".weird"], &[]);
        let info = parse(&odd_only).unwrap();
        assert!(protection(&odd_only, &info).is_empty());
    }

    #[test]
    fn a_file_is_read_and_a_text_file_is_refused() {
        let dir = std::env::temp_dir().join(format!("vuretro-pe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.exe"), build_pe(false, &[], &["d3d8.dll"])).unwrap();
        std::fs::write(dir.join("b.txt"), "hello").unwrap();
        assert_eq!(read(&dir.join("a.exe")).unwrap().0.imports, ["d3d8.dll"]);
        assert!(read(&dir.join("b.txt")).is_err());
        assert!(read(&dir.join("none.exe")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dxmt_is_suggested_on_apple_chips_and_dxvk_only_where_the_gpu_can_run_it() {
        let d11 = Suggestion {
            window: Some("zoom"),
            renderer: Some("dxvk"),
            ..Default::default()
        };
        let apple = Graphics {
            apple_silicon: true,
            gpu: "Apple M5 Pro".into(),
        };
        let (s, note) = fit_to(d11.clone(), &apple, false);
        assert_eq!((s.window, s.renderer), (Some("desktop"), Some("dxmt")));
        assert_eq!(s.size, Some("1280x800"));
        assert!(note.unwrap().contains("dxmt"));
        // nothing else changes: Direct3D 9 and DirectDraw games keep wined3d
        let d9 = Suggestion {
            window: Some("zoom"),
            renderer: Some("wined3d"),
            ..Default::default()
        };
        assert_eq!(fit_to(d9.clone(), &apple, false), (d9, None));
        let amd = Graphics {
            apple_silicon: false,
            gpu: "AMD Radeon Pro 5500M".into(),
        };
        let (s, note) = fit_to(d11, &amd, false);
        // never DXMT off Apple chips
        assert_ne!(s.renderer, Some("dxmt"));
        if cfg!(target_os = "macos") {
            assert_eq!(s.renderer, Some("wined3d"));
            assert!(note.unwrap().contains("AMD Radeon Pro 5500M"));
        } else {
            assert_eq!(s.renderer, Some("dxvk"));
        }
    }

    #[test]
    fn direct3d_12_goes_to_d3dmetal_only_where_it_can_run() {
        let info = PeInfo {
            is_64bit: true,
            imports: vec!["d3d12.dll".into(), "dxgi.dll".into()],
            sections: vec![],
        };
        let s = suggest(&info);
        assert_eq!(s.renderer, Some("d3dmetal"));
        let apple = Graphics {
            apple_silicon: true,
            gpu: "Apple M5 Pro".into(),
        };
        assert_eq!(fit_to(s.clone(), &apple, true), (s.clone(), None));
        let (none, note) = fit_to(s.clone(), &apple, false);
        assert_eq!(none.renderer, None);
        assert!(note.unwrap().contains("Game Porting Toolkit"));
        let amd = Graphics {
            apple_silicon: false,
            gpu: "AMD".into(),
        };
        let (none, note) = fit_to(s, &amd, true);
        assert_eq!(none.renderer, None);
        assert!(note.unwrap().contains("Apple chip"));
    }
}
