//! Apple's Game Porting Toolkit (D3DMetal: Direct3D 11 and 12 over Metal, 64-bit games, Apple
//! chips only). Apple's licence does not let the app bundle or fetch it, so the person points to
//! their own copy (the `.dmg` of "Evaluation environment for Windows games", or its folder, mounted
//! or unpacked) and the app copies what it needs into `<data>/native/gptk`:
//!
//! ```text
//! lib/external/D3DMetal.framework      the Metal side (a bundle, with links inside)
//! lib/external/libd3dshared.dylib
//! lib/wine/x86_64-windows/d3d11.dll …  Wine's Direct3D libraries that call D3DMetal
//! lib/wine/x86_64-unix/d3d11.so …      the Unix halves of those
//! ```
//!
//! This is how Apple lays it out in the image (`redist/lib/{external,wine}`); the folder holding
//! `external` and `wine` is searched for, wherever it is. Nothing from the image is ever run.

use super::machine::Graphics;
use super::renderer_files::Folder;
use std::path::{Path, PathBuf};
use std::process::Command;
use vuretro_core::paths::Paths;

/// The renderer id of a game that uses it.
pub const RENDERER: &str = "d3dmetal";
/// The mark in a game's Windows that says the libraries are there.
pub const MARK: &str = "d3dmetal";

/// The libraries (of `x86_64-windows`) put in a game's Windows, as far as the import has them.
pub(super) const DLLS: [&str; 9] = [
    "d3d10.dll",
    "d3d10_1.dll",
    "d3d10core.dll",
    "d3d11.dll",
    "d3d12.dll",
    "dxgi.dll",
    "atidxx64.dll",
    "nvapi64.dll",
    "nvofapi64.dll",
];
/// What the game must find first: the libraries above, not the ones of Wine.
pub const OVERRIDES: &str = "d3d10core,d3d11,d3d12,dxgi=n,b";
/// The files of `lib/wine/*` that are kept (names start with one of these): the rest of the
/// image's Wine is not needed.
const KEEP: [&str; 5] = ["d3d", "dxgi", "atidxx64", "nvapi", "nvofapi"];

/// Where the import is.
pub fn dir(paths: &Paths) -> PathBuf {
    paths.native_dir().join("gptk")
}

fn complete(dir: &Path) -> bool {
    dir.join("lib/external/D3DMetal.framework").is_dir()
        && dir.join("lib/external/libd3dshared.dylib").is_file()
        && dir.join("lib/wine/x86_64-windows/d3d11.dll").is_file()
        && dir.join("lib/wine/x86_64-windows/dxgi.dll").is_file()
}

/// A copy of the toolkit was imported.
pub fn imported(paths: &Paths) -> bool {
    complete(&dir(paths))
}

/// Whether a game can be set to `d3dmetal` on this computer, or why not, in plain words.
pub fn check(paths: &Paths, graphics: &Graphics) -> Result<(), String> {
    check_with(imported(paths), graphics)
}

/// `check`, after the toolkit was looked for where people keep it (see `auto_import`): nobody
/// has to import it by hand when it is on the computer.
pub fn ensure(paths: &Paths, graphics: &Graphics) -> Result<(), String> {
    if graphics.apple_silicon && !imported(paths) {
        if let Some(Err(e)) = auto_import(paths) {
            return Err(e);
        }
    }
    check(paths, graphics)
}

/// Whether `d` is the folder of the toolkit's libraries (Apple's `redist/lib`), looked at without
/// going down: a volume holds it at its root, in `lib`, or in `redist/lib`.
fn holds_lib(d: &Path) -> Option<PathBuf> {
    ["", "lib", "redist/lib"]
        .iter()
        .map(|rel| d.join(rel))
        .find(|c| {
            c.join("external/D3DMetal.framework").is_dir()
                && c.join("external/libd3dshared.dylib").is_file()
                && c.join("wine").is_dir()
        })
}

/// A file that is named like Apple's image ("Game_Porting_Toolkit_1.1.dmg", "Evaluation
/// environment for Windows games 3.0.dmg").
fn looks_like_toolkit(name: &str) -> bool {
    let n = name.to_ascii_lowercase().replace(['_', '-'], " ");
    n.ends_with(".dmg")
        && (n.contains("game porting toolkit")
            || n.contains("evaluation environment for windows games")
            || n.contains("gptk"))
}

/// Where the toolkit may already be on this computer: a mounted image or folder in `volumes`, or
/// an image with its name in one of `folders` (Downloads, Desktop). Only the top of each is read.
pub fn find_source_in(folders: &[PathBuf], volumes: &Path) -> Option<PathBuf> {
    let mut mounted: Vec<PathBuf> = std::fs::read_dir(volumes)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    mounted.sort();
    if let Some(found) = mounted.iter().find_map(|v| holds_lib(v)) {
        return Some(found);
    }
    for folder in folders {
        let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter(|e| looks_like_toolkit(&e.file_name().to_string_lossy()))
            .map(|e| e.path())
            .collect();
        files.sort();
        // the newest name last: a higher version
        if let Some(f) = files.pop() {
            return Some(f);
        }
    }
    None
}

/// The toolkit on this computer, if it is where people put it.
pub fn find_source() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    find_source_in(
        &[home.join("Downloads"), home.join("Desktop")],
        Path::new("/Volumes"),
    )
}

/// Import the toolkit from where it was found, if it is not imported yet. `None`: nothing to do
/// (imported already) or nothing found.
pub fn auto_import(paths: &Paths) -> Option<Result<String, String>> {
    if imported(paths) {
        return None;
    }
    // no test looks through the folders of the person
    if cfg!(test) {
        return None;
    }
    let source = find_source()?;
    Some(import(paths, &source))
}

fn check_with(imported: bool, graphics: &Graphics) -> Result<(), String> {
    if !graphics.apple_silicon {
        return Err(
            "D3DMetal (Apple's Game Porting Toolkit) only works on a Mac with an Apple chip (M1 or later)".into(),
        );
    }
    if !imported {
        return Err("D3DMetal needs Apple's Game Porting Toolkit, which this app cannot include: import your own copy of it (its .dmg) first".into());
    }
    Ok(())
}

/// The folder of `root` (or under it, a few levels down) that holds `external/D3DMetal.framework`,
/// `external/libd3dshared.dylib` and `wine/`: Apple's `redist/lib`. Links are not followed.
fn find_lib(root: &Path) -> Option<PathBuf> {
    let mut level = vec![root.to_path_buf()];
    for _ in 0..5 {
        let mut next = Vec::new();
        level.sort();
        for d in &level {
            if d.join("external/D3DMetal.framework").is_dir()
                && d.join("external/libd3dshared.dylib").is_file()
                && d.join("wine").is_dir()
            {
                return Some(d.clone());
            }
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                if e.file_type().is_ok_and(|t| t.is_dir()) {
                    next.push(e.path());
                }
            }
        }
        level = next;
    }
    None
}

/// Copy a folder with what is inside it, links kept as links (a framework has some).
fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let out = Command::new("/bin/cp")
        .arg("-R")
        .arg(from)
        .arg(to)
        .output()
        .map_err(|e| format!("cannot copy: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "cannot copy {}: {}",
            from.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Copy the files of `lib/wine/<kind>` that the toolkit's Direct3D is made of.
fn copy_wine_files(lib: &Path, staged: &Path, kind: &str) -> Result<(), String> {
    let (from, to) = (lib.join("wine").join(kind), staged.join("wine").join(kind));
    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(&from).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if KEEP.iter().any(|k| name.starts_with(k)) && e.file_type().is_ok_and(|t| t.is_file()) {
            std::fs::copy(e.path(), to.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    Ok(())
}

/// Import the toolkit from the folder `source` (mounted or unpacked): checked first, copied into a
/// new folder and put in place only when whole. Gives a line to show.
pub fn import_folder(paths: &Paths, source: &Path) -> Result<String, String> {
    let lib = find_lib(source).ok_or(
        "That is not the Game Porting Toolkit: there is no folder with D3DMetal.framework, libd3dshared.dylib and wine in it (it is redist/lib on Apple's image)",
    )?;
    let target = dir(paths);
    let staged = target.with_extension("new");
    let _ = std::fs::remove_dir_all(&staged);
    let staged_lib = staged.join("lib");
    let done = (|| {
        let ext = staged_lib.join("external");
        std::fs::create_dir_all(&ext).map_err(|e| e.to_string())?;
        copy_tree(
            &lib.join("external/D3DMetal.framework"),
            &ext.join("D3DMetal.framework"),
        )?;
        std::fs::copy(
            lib.join("external/libd3dshared.dylib"),
            ext.join("libd3dshared.dylib"),
        )
        .map_err(|e| format!("libd3dshared.dylib: {e}"))?;
        for kind in ["x86_64-windows", "x86_64-unix"] {
            copy_wine_files(&lib, &staged_lib, kind)?;
        }
        if !complete(&staged) {
            return Err("The toolkit has no Direct3D 11 libraries (d3d11.dll, dxgi.dll) where they should be".to_string());
        }
        let _ = std::fs::remove_dir_all(&target);
        std::fs::rename(&staged, &target).map_err(|e| e.to_string())
    })();
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&staged);
    }
    done?;
    Ok("Game Porting Toolkit (D3DMetal) is imported".into())
}

/// Detaches an image when it goes out of scope, on every path.
struct Mounted {
    point: PathBuf,
}

impl Drop for Mounted {
    fn drop(&mut self) {
        let detach = |force: bool| {
            let mut c = Command::new("/usr/bin/hdiutil");
            c.arg("detach").arg(&self.point).arg("-quiet");
            if force {
                c.arg("-force");
            }
            c.output().is_ok_and(|o| o.status.success())
        };
        if !detach(false) {
            detach(true);
        }
        let _ = std::fs::remove_dir(&self.point);
    }
}

fn mount(dmg: &Path) -> Result<Mounted, String> {
    let point = std::env::temp_dir().join(format!(
        "vuretro-gptk-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir(&point).map_err(|e| e.to_string())?;
    let out = Command::new("/usr/bin/hdiutil")
        .args([
            "attach",
            "-readonly",
            "-nobrowse",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(&point)
        .arg(dmg)
        .stdin(std::process::Stdio::null())
        .output();
    // a guard first: a half-done attach is detached too
    let mounted = Mounted { point };
    match out {
        Ok(o) if o.status.success() => Ok(mounted),
        Ok(o) => Err(format!(
            "The disk image could not be opened: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )),
        Err(e) => Err(format!("The disk image could not be opened: {e}")),
    }
}

/// Import from what the person chose: a `.dmg` (opened read-only, searched, copied from, closed)
/// or a folder.
pub fn import(paths: &Paths, source: &Path) -> Result<String, String> {
    if source.is_dir() {
        return import_folder(paths, source);
    }
    let is_dmg = source
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dmg"));
    if !source.is_file() || !is_dmg {
        return Err("Choose the .dmg of the Game Porting Toolkit, or its folder".into());
    }
    let mounted = mount(source)?;
    let result = import_folder(paths, &mounted.point);
    drop(mounted);
    result
}

/// Variables for a game that uses it: the Metal side and the Unix halves are found by Wine. The
/// engine's own `DYLD_FALLBACK_LIBRARY_PATH` (if it has one) keeps its entries after ours.
pub fn merge_env(paths: &Paths, env: &mut Vec<(String, String)>) {
    let lib = dir(paths).join("lib");
    let external = lib.join("external").display().to_string();
    match env
        .iter_mut()
        .find(|(k, _)| k == "DYLD_FALLBACK_LIBRARY_PATH")
    {
        Some((_, v)) => *v = format!("{external}:{v}"),
        None => env.push((
            "DYLD_FALLBACK_LIBRARY_PATH".into(),
            format!("{external}:/usr/lib"),
        )),
    }
    env.push(("WINEDLLPATH".into(), lib.join("wine").display().to_string()));
    // `ROSETTA_ADVERTISE_AVX` is not set here: `machine_env` (wine_installer.rs) sets it, and only
    // where the process really runs translated by Rosetta
}

/// Where the toolkit's libraries for a game's Windows are (64-bit only).
pub(super) fn libraries(paths: &Paths) -> PathBuf {
    dir(paths).join("lib/wine/x86_64-windows")
}

/// Where the libraries for the 64-bit folder of a game's Windows (one of `folders`) are, and their
/// names: as far as the import has them.
pub(super) fn source(
    paths: &Paths,
    folders: &[Folder],
) -> Result<(PathBuf, Vec<&'static str>), String> {
    if !imported(paths) {
        return Err("the Game Porting Toolkit is not imported".into());
    }
    if !folders.iter().any(|f| f.name == "system32") {
        return Err("this game's Windows has no 64-bit part: D3DMetal is for 64-bit games".into());
    }
    let from = libraries(paths);
    let names = DLLS
        .into_iter()
        .filter(|dll| from.join(dll).is_file())
        .collect();
    Ok((from, names))
}

#[cfg(test)]
mod tests {
    use super::super::renderer_files::{failure, put_in, Record};
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vuretro-gptk-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn touch(at: &Path, rel: &str) {
        let p = at.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "x").unwrap();
    }

    /// A made-up image laid out as Apple's is (`redist/lib/{external,wine}`); no real one was
    /// available.
    fn fake_image(at: &Path) {
        let lib = "redist/lib";
        touch(
            at,
            &format!("{lib}/external/D3DMetal.framework/Versions/A/D3DMetal"),
        );
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            "A",
            at.join(lib)
                .join("external/D3DMetal.framework/Versions/Current"),
        )
        .unwrap();
        touch(at, &format!("{lib}/external/libd3dshared.dylib"));
        for f in ["d3d11.dll", "d3d12.dll", "dxgi.dll", "kernel32.dll"] {
            touch(at, &format!("{lib}/wine/x86_64-windows/{f}"));
        }
        for f in ["d3d11.so", "dxgi.so", "ntdll.so"] {
            touch(at, &format!("{lib}/wine/x86_64-unix/{f}"));
        }
    }

    fn paths(root: &Path) -> Paths {
        Paths::new(root.join("data"))
    }

    fn mac(apple: bool) -> Graphics {
        Graphics {
            apple_silicon: apple,
            gpu: String::new(),
        }
    }

    #[test]
    fn a_layout_like_apples_is_imported_with_only_what_is_needed() {
        // the copy is made with `/bin/cp` (the toolkit is Apple's: there is no Windows copy)
        if !cfg!(unix) {
            return;
        }
        let root = temp("import");
        fake_image(&root.join("image"));
        let p = paths(&root);
        assert!(!imported(&p));
        import(&p, &root.join("image")).unwrap();
        assert!(imported(&p));
        let g = dir(&p).join("lib");
        assert!(g
            .join("external/D3DMetal.framework/Versions/A/D3DMetal")
            .is_file());
        #[cfg(unix)]
        assert!(g
            .join("external/D3DMetal.framework/Versions/Current")
            .symlink_metadata()
            .unwrap()
            .file_type()
            .is_symlink());
        assert!(g.join("wine/x86_64-windows/d3d12.dll").is_file());
        assert!(g.join("wine/x86_64-unix/d3d11.so").is_file());
        assert!(!g.join("wine/x86_64-windows/kernel32.dll").exists());
        assert!(!g.join("wine/x86_64-unix/ntdll.so").exists());
        assert!(!dir(&p).with_extension("new").exists());
        // the same again replaces it
        import(&p, &root.join("image")).unwrap();
    }

    #[test]
    fn something_else_is_refused_and_leaves_nothing() {
        let root = temp("refuse");
        let p = paths(&root);
        let empty = root.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert!(import(&p, &empty)
            .unwrap_err()
            .contains("not the Game Porting Toolkit"));
        assert!(import(&p, &root.join("missing.dmg")).is_err());
        touch(&root, "notes.txt");
        assert!(import(&p, &root.join("notes.txt")).is_err());
        // a toolkit without the Direct3D 11 libraries is not taken in halves
        let half = root.join("half");
        touch(&half, "lib/external/D3DMetal.framework/D3DMetal");
        touch(&half, "lib/external/libd3dshared.dylib");
        std::fs::create_dir_all(half.join("lib/wine/x86_64-windows")).unwrap();
        assert!(import(&p, &half).is_err());
        assert!(!imported(&p) && !dir(&p).exists());
        assert!(!dir(&p).with_extension("new").exists());
    }

    #[test]
    fn the_renderer_says_why_it_cannot_be_used() {
        assert!(check_with(true, &mac(true)).is_ok());
        assert!(check_with(true, &mac(false))
            .unwrap_err()
            .contains("Apple chip"));
        assert!(check_with(false, &mac(true))
            .unwrap_err()
            .contains("import your own copy"));
        // the chip is told first
        assert!(check_with(false, &mac(false))
            .unwrap_err()
            .contains("Apple chip"));
    }

    #[test]
    fn the_libraries_go_in_the_windows_of_a_game_and_the_environment_finds_them() {
        // the copy is made with `/bin/cp` (the toolkit is Apple's: there is no Windows copy)
        if !cfg!(unix) {
            return;
        }
        let root = temp("use");
        fake_image(&root.join("image"));
        let p = paths(&root);
        let prefix = root.join("prefix");
        let put = |p: &Paths, prefix: &Path| {
            let target = prefix.join("drive_c/windows/system32");
            let folder = target.is_dir().then(|| Folder {
                name: "system32",
                target,
                engine: PathBuf::from("/nowhere"),
                known: Vec::new(),
            });
            let (from, names) = source(p, folder.as_slice())?;
            let done = put_in(&folder.unwrap(), &from, &names, &Record::default());
            failure(&done).map_or(Ok(()), Err)
        };
        assert!(put(&p, &prefix).is_err(), "not imported yet");
        import(&p, &root.join("image")).unwrap();
        assert!(put(&p, &prefix).is_err(), "no 64-bit Windows");
        std::fs::create_dir_all(prefix.join("drive_c/windows/system32")).unwrap();
        put(&p, &prefix).unwrap();
        let sys = prefix.join("drive_c/windows/system32");
        assert!(sys.join("d3d11.dll").is_file() && sys.join("dxgi.dll").is_file());
        assert!(!sys.join("kernel32.dll").exists());

        let mut env = vec![(
            "DYLD_FALLBACK_LIBRARY_PATH".to_string(),
            "/e/lib".to_string(),
        )];
        merge_env(&p, &mut env);
        let dyld = &env
            .iter()
            .find(|(k, _)| k == "DYLD_FALLBACK_LIBRARY_PATH")
            .unwrap()
            .1;
        assert!(dyld.starts_with(&dir(&p).join("lib/external").display().to_string()));
        assert!(dyld.ends_with(":/e/lib"));
        assert!(env
            .iter()
            .any(|(k, v)| k == "WINEDLLPATH" && v.ends_with("lib/wine")));
        assert!(!env.iter().any(|(k, _)| k == "ROSETTA_ADVERTISE_AVX"));
        let mut none = Vec::new();
        merge_env(&p, &mut none);
        assert!(none[0].1.ends_with(":/usr/lib"));
    }

    #[test]
    fn the_toolkit_is_found_where_people_keep_it() {
        let root = temp("find");
        let (downloads, volumes) = (root.join("Downloads"), root.join("Volumes"));
        std::fs::create_dir_all(&downloads).unwrap();
        std::fs::create_dir_all(volumes.join("Other")).unwrap();
        assert_eq!(
            find_source_in(std::slice::from_ref(&downloads), &volumes),
            None
        );
        std::fs::write(downloads.join("notes.dmg"), b"x").unwrap();
        assert_eq!(
            find_source_in(std::slice::from_ref(&downloads), &volumes),
            None
        );
        std::fs::write(downloads.join("Game_Porting_Toolkit_1.0.dmg"), b"x").unwrap();
        std::fs::write(downloads.join("Game_Porting_Toolkit_1.1.dmg"), b"x").unwrap();
        assert_eq!(
            find_source_in(std::slice::from_ref(&downloads), &volumes),
            Some(downloads.join("Game_Porting_Toolkit_1.1.dmg"))
        );
        // an image that is mounted already comes first
        let lib = volumes.join("Evaluation environment for Windows games 1.1/redist/lib");
        std::fs::create_dir_all(lib.join("external/D3DMetal.framework")).unwrap();
        std::fs::write(lib.join("external/libd3dshared.dylib"), b"x").unwrap();
        std::fs::create_dir_all(lib.join("wine")).unwrap();
        assert_eq!(find_source_in(&[downloads], &volumes), Some(lib));
    }

    #[test]
    fn a_dmg_that_is_not_one_is_detached_and_reported() {
        if !cfg!(target_os = "macos") {
            return;
        }
        let root = temp("baddmg");
        touch(&root, "fake.dmg");
        let err = import(&paths(&root), &root.join("fake.dmg")).unwrap_err();
        assert!(err.contains("could not be opened"), "{err}");
    }
}
