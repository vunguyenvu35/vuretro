//! The choices of a person for a Windows game that runs under Wine: the version of Windows it is
//! told it runs on, how its window is made, what it needs besides Wine. A `PcProfile` is kept
//! beside the game; the rules here say what a profile may hold. No I/O: the file is read and
//! written by the adapter, and applied by the code that sets the game up.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The versions of Windows that Wine can report, with the names the person sees. The first part
/// is what Wine's registry takes.
pub const WINDOWS_VERSIONS: [(&str, &str); 18] = [
    ("win11", "Windows 11"),
    ("win10", "Windows 10"),
    ("win81", "Windows 8.1"),
    ("win8", "Windows 8"),
    ("win7", "Windows 7"),
    ("win2008r2", "Windows 2008 R2"),
    ("win2008", "Windows 2008"),
    ("vista", "Windows Vista"),
    ("win2003", "Windows 2003"),
    ("winxp", "Windows XP"),
    ("win2k", "Windows 2000"),
    ("winme", "Windows ME"),
    ("win98", "Windows 98"),
    ("nt40", "Windows NT 4.0"),
    ("win95", "Windows 95"),
    ("win31", "Windows 3.1"),
    ("win30", "Windows 3.0"),
    ("win20", "Windows 2.0"),
];

/// A thing a game may need besides Wine, installed once into its Windows by `winetricks`.
pub struct Dependency {
    pub id: &'static str,
    pub label: &'static str,
    /// The verbs of `winetricks` that install it.
    pub verbs: &'static [&'static str],
}

/// The dependencies a person can pick. A closed list: a verb of a recipe is free, this is not.
pub const DEPENDENCIES: [Dependency; 4] = [
    Dependency {
        id: "vcrun2015",
        label: "Visual C++ 2015 runtime",
        verbs: &["vcrun2015"],
    },
    Dependency {
        id: "directx9",
        label: "DirectX 9 libraries (d3dx9)",
        verbs: &["d3dx9"],
    },
    Dependency {
        id: "openal",
        label: "OpenAL",
        verbs: &["openal"],
    },
    Dependency {
        id: "lavfilters",
        label: "LAV Filters (video in cutscenes)",
        verbs: &["lavfilters"],
    },
];

/// How the window of a game is made: `frame` (a window of its own, by cnc-ddraw), `desktop` (a
/// virtual desktop of Wine) or `zoom` (a window the app makes as big as the screen).
pub const WINDOW_MODES: [&str; 3] = ["frame", "desktop", "zoom"];
/// What draws Direct3D: Wine's own (`wined3d`), DXVK (`dxvk` for 10/11, `dxvk9` for 9), DXMT
/// (`dxmt`, 10/11 over Metal) or D3DMetal (the Game Porting Toolkit the person imported, Apple
/// chips only).
pub const RENDERERS: [&str; 5] = ["wined3d", "dxvk", "dxvk9", "dxmt", "d3dmetal"];

/// The sizes offered for the window of a game (`WxH`); any size from 320 to 7680 can be typed.
pub const WINDOW_SIZES: [&str; 6] = [
    "640x480",
    "800x600",
    "1024x768",
    "1280x960",
    "1600x1200",
    "1920x1440",
];
/// How the picture of a game is scaled to its window: `smooth` (OpenGL, which filters) or
/// `basic` (GDI: plain and fast).
pub const SCALINGS: [&str; 2] = ["smooth", "basic"];

/// Whether `size` is a window size as `WxH` with both between 320 and 7680.
pub fn valid_size(size: &str) -> bool {
    let Some((w, h)) = size.split_once('x') else {
        return false;
    };
    let ok = |n: &str| {
        n.len() <= 4
            && n.chars().all(|c| c.is_ascii_digit())
            && n.parse::<u32>().is_ok_and(|v| (320..=7680).contains(&v))
    };
    ok(w) && ok(h)
}

/// The installer a game was set up from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InstallerInfo {
    /// The file that was run.
    pub file: String,
    /// What kind it is (`setupfactory`, `installshield`, `inno`, `nsis`, `msi`, `unknown`).
    pub kind: String,
}

/// What a person chose for a game. A field left out (`None`, empty) means "as the recipe or the
/// app decides".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PcProfile {
    /// The name shown in the library.
    #[serde(default)]
    pub name: String,
    /// The Windows version Wine reports (a key of [`WINDOWS_VERSIONS`]).
    #[serde(default)]
    pub windows: Option<String>,
    /// How the window is made (one of [`WINDOW_MODES`]); the app picks when it is left out.
    #[serde(default)]
    pub window: Option<String>,
    /// What draws Direct3D (one of [`RENDERERS`]).
    #[serde(default)]
    pub renderer: Option<String>,
    /// Ids of [`DEPENDENCIES`].
    #[serde(default)]
    pub dependencies: Vec<String>,
    /// More entries for `WINEDLLOVERRIDES` (`quartz=n,b`).
    #[serde(default)]
    pub overrides: Vec<String>,
    /// More environment variables for the game's process.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// The id of the Wine that runs the game (see the engines of the adapter); the default one
    /// when it is left out.
    #[serde(default)]
    pub engine: Option<String>,
    /// The size of the window of the game, `WxH`: forced when it is set, else the game's own.
    #[serde(default)]
    pub size: Option<String>,
    /// Keep the proportions of the picture when it is scaled to the window (black bars where
    /// they differ). `None` is yes.
    #[serde(default)]
    pub keep_aspect: Option<bool>,
    /// How the picture is scaled (one of [`SCALINGS`]); the app picks when it is left out.
    #[serde(default)]
    pub scaling: Option<String>,
    /// Let the game see the files of the person (`Z:` and the folders of the user). Off: the
    /// Windows of the game only has what is in it.
    #[serde(default)]
    pub host_access: bool,
    /// What the person said the file they chose is: `true` a game that is there already (its
    /// folder is copied), `false` an installer (it is run). Only read when a game is installed;
    /// `None` leaves it to the app's guess.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preinstalled: Option<bool>,
    /// The installer the game was set up from, if it was.
    #[serde(default)]
    pub installer: Option<InstallerInfo>,
    /// The program that Play starts, a path on `C:`, when the game was installed.
    #[serde(default)]
    pub program: Option<String>,
    /// A note of the person (or of the app, about the game).
    #[serde(default)]
    pub notes: String,
}

fn plain(text: &str, extra: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// Whether `entry` is a DLL override as `WINEDLLOVERRIDES` takes it (`name=mode`).
pub fn valid_override(entry: &str) -> bool {
    entry
        .split_once('=')
        .is_some_and(|(name, mode)| plain(name, "_.-*") && plain(mode, ",_"))
}

/// Whether `name` may be set as an environment variable of a game: capitals, digits and `_`,
/// and not one the app owns.
pub fn valid_env_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !["WINEPREFIX", "WINEDLLOVERRIDES", "WINEDEBUG", "WINESERVER"].contains(&name)
}

/// Whether `id` can name an engine (it becomes the name of a folder).
pub fn valid_engine_id(id: &str) -> bool {
    id.len() <= 64 && plain(id, "_.-") && !id.starts_with('.')
}

/// The verbs of `winetricks` for some dependency ids, each once, in order. An id that is not in
/// the list gives none.
pub fn dependency_verbs(ids: &[String]) -> Vec<&'static str> {
    let mut verbs: Vec<&'static str> = Vec::new();
    for id in ids {
        if let Some(d) = DEPENDENCIES.iter().find(|d| d.id == id) {
            for v in d.verbs {
                if !verbs.contains(v) {
                    verbs.push(v);
                }
            }
        }
    }
    verbs
}

impl PcProfile {
    /// Check what a person (or a file) put in the profile. Errors name the problem.
    pub fn validate(&self) -> Result<(), String> {
        let bad_text = |s: &str, max: usize| s.chars().count() > max || s.contains(['\0', '\r']);
        if bad_text(&self.name, 120) || self.name.contains('\n') {
            return Err("the name is too long or has a character it cannot have".into());
        }
        if bad_text(&self.notes, 4000) {
            return Err("the note is too long".into());
        }
        if let Some(w) = &self.windows {
            if !WINDOWS_VERSIONS.iter().any(|(k, _)| k == w) {
                return Err(format!("\"{w}\" is not a version of Windows"));
            }
        }
        if let Some(w) = &self.window {
            if !WINDOW_MODES.contains(&w.as_str()) {
                return Err(format!("a window is {}", WINDOW_MODES.join(", ")));
            }
        }
        if let Some(r) = &self.renderer {
            if !RENDERERS.contains(&r.as_str()) {
                return Err(format!("a renderer is {}", RENDERERS.join(", ")));
            }
        }
        if let Some(size) = &self.size {
            if !valid_size(size) {
                return Err(format!(
                    "\"{size}\" is not a window size: write it as 1024x768 (320 to 7680)"
                ));
            }
        }
        if let Some(sc) = &self.scaling {
            if !SCALINGS.contains(&sc.as_str()) {
                return Err(format!("a scaling is {}", SCALINGS.join(" or ")));
            }
        }
        if let Some(d) = self
            .dependencies
            .iter()
            .find(|d| !DEPENDENCIES.iter().any(|k| k.id == d.as_str()))
        {
            return Err(format!("\"{d}\" is not a dependency the app knows"));
        }
        if let Some(o) = self.overrides.iter().find(|o| !valid_override(o)) {
            return Err(format!("\"{o}\" is not a DLL override"));
        }
        if let Some((k, v)) = self
            .env
            .iter()
            .find(|(k, v)| !valid_env_name(k) || v.contains(['\n', '\r', '\0']))
        {
            return Err(format!("\"{k}={v}\" is not a variable a game may set"));
        }
        if let Some(e) = &self.engine {
            if !valid_engine_id(e) {
                return Err(format!("\"{e}\" is not the name of an engine"));
            }
        }
        if let Some(p) = &self.program {
            if p.contains(['\0', '\n', '\r']) {
                return Err("the program has a character it cannot have".into());
            }
        }
        Ok(())
    }
}

/// What the wizard learns from an installer file before it is run.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcInstallerInfo {
    pub file: String,
    /// A name for the game, from the name of the file.
    pub name: String,
    /// `setupfactory`, `installshield`, `inno`, `nsis`, `msi` or `unknown`.
    pub kind: String,
    /// Whether it can be run without questions (otherwise the person follows it in a window).
    pub silent: bool,
    pub size: u64,
    /// The app's guess: the file is a game that is there already (no installer), whose folder is
    /// copied, rather than an installer to run. The person can say otherwise in the profile.
    pub preinstalled: bool,
}

/// The result of installing a game.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcInstalled {
    /// The file that stands for the game in the library.
    pub entry: String,
    /// The program that Play starts, a path on `C:`.
    pub program: String,
    /// Every program the installer left that could be the game, the first being the chosen one.
    pub programs: Vec<String>,
    /// What was kept for the game (the choices, with what the app decided where none was made).
    pub profile: PcProfile,
    /// Signs that the game checks for its original disc (see `pe_info::protection`).
    pub protection: Vec<String>,
    /// Things the person should know (what was suggested, what failed and was left).
    pub notes: Vec<String>,
}

/// A program that can be started for a game.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcProgram {
    /// Where it is, as Windows says it: a path on `C:` (the Windows of the game) or on `D:` (the
    /// files of its disc).
    pub path: String,
    pub size: u64,
    /// An uninstaller, a setup or a redistributable: not likely to be what to play.
    pub helper: bool,
}

/// A Wine that can run a game: the one the app fetched (`default`) or one the person added.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PcEngine {
    pub id: String,
    pub name: String,
    /// The program of Wine; empty when the engine is not on this computer yet.
    pub path: String,
    /// The one the app manages (fetched and checked by it); the others are the person's.
    pub builtin: bool,
}

/// What the UI needs to draw the choices: the lists above, as data.
#[derive(Debug, Clone, Serialize)]
pub struct PcOptions {
    pub windows: Vec<(String, String)>,
    pub window_modes: Vec<String>,
    pub renderers: Vec<String>,
    pub dependencies: Vec<(String, String)>,
    pub sizes: Vec<String>,
    pub scalings: Vec<String>,
}

impl PcOptions {
    pub fn current() -> PcOptions {
        PcOptions {
            windows: WINDOWS_VERSIONS
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            window_modes: WINDOW_MODES.iter().map(|s| s.to_string()).collect(),
            renderers: RENDERERS.iter().map(|s| s.to_string()).collect(),
            dependencies: DEPENDENCIES
                .iter()
                .map(|d| (d.id.to_string(), d.label.to_string()))
                .collect(),
            sizes: WINDOW_SIZES.iter().map(|s| s.to_string()).collect(),
            scalings: SCALINGS.iter().map(|s| s.to_string()).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_profile_is_valid_and_means_leave_it_to_the_app() {
        let p = PcProfile::default();
        assert!(p.validate().is_ok());
        assert!(p.windows.is_none() && p.window.is_none() && p.engine.is_none());
        assert!(
            !p.host_access,
            "the files of the person are not shared by default"
        );
    }

    #[test]
    fn what_a_profile_may_hold_is_checked() {
        let ok = |f: &dyn Fn(&mut PcProfile)| {
            let mut p = PcProfile::default();
            f(&mut p);
            p.validate()
        };
        assert!(ok(&|p| p.windows = Some("winxp".into())).is_ok());
        assert!(ok(&|p| p.windows = Some("windows xp".into())).is_err());
        assert!(ok(&|p| p.window = Some("frame".into())).is_ok());
        assert!(ok(&|p| p.window = Some("fullscreen".into())).is_err());
        assert!(ok(&|p| p.renderer = Some("dxvk".into())).is_ok());
        assert!(ok(&|p| p.renderer = Some("dxmt".into())).is_ok());
        assert!(ok(&|p| p.renderer = Some("d3dmetal".into())).is_ok());
        assert!(ok(&|p| p.renderer = Some("metal".into())).is_err());
        assert!(ok(&|p| p.dependencies = vec!["openal".into()]).is_ok());
        assert!(ok(&|p| p.dependencies = vec!["rm -rf".into()]).is_err());
        assert!(ok(&|p| p.overrides = vec!["quartz=n,b".into()]).is_ok());
        assert!(ok(&|p| p.overrides = vec!["quartz".into()]).is_err());
        assert!(ok(&|p| {
            p.env.insert("WINEMSYNC".into(), "1".into());
        })
        .is_ok());
        assert!(ok(&|p| {
            p.env.insert("WINEPREFIX".into(), "/tmp".into());
        })
        .is_err());
        assert!(ok(&|p| p.engine = Some("sikarugir-10.0".into())).is_ok());
        assert!(ok(&|p| p.engine = Some("../x".into())).is_err());
        assert!(ok(&|p| p.name = "a".repeat(121)).is_err());
        assert!(ok(&|p| p.size = Some("1024x768".into())).is_ok());
        assert!(ok(&|p| p.size = Some("320x320".into())).is_ok());
        for bad in [
            "1024",
            "1024x",
            "x768",
            "10x10",
            "99999x768",
            "1024X768",
            "1024x768; rm",
            "-1x-1",
        ] {
            assert!(ok(&|p| p.size = Some(bad.into())).is_err(), "{bad}");
        }
        assert!(ok(&|p| p.scaling = Some("smooth".into())).is_ok());
        assert!(ok(&|p| p.scaling = Some("fancy".into())).is_err());
        assert!(ok(&|p| p.keep_aspect = Some(false)).is_ok());
    }

    #[test]
    fn the_version_list_has_xp_and_the_dependencies_give_their_verbs_once() {
        assert!(WINDOWS_VERSIONS
            .iter()
            .any(|(k, v)| *k == "winxp" && *v == "Windows XP"));
        let ids: Vec<String> = ["openal", "nonsense", "openal", "directx9"]
            .map(String::from)
            .to_vec();
        assert_eq!(dependency_verbs(&ids), ["openal", "d3dx9"]);
    }

    #[test]
    fn a_profile_round_trips_through_json_and_old_files_still_read() {
        let mut p = PcProfile {
            name: "Game".into(),
            windows: Some("winxp".into()),
            dependencies: vec!["openal".into()],
            ..PcProfile::default()
        };
        p.installer = Some(InstallerInfo {
            file: "/x/setup.exe".into(),
            kind: "inno".into(),
        });
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<PcProfile>(&json).unwrap(), p);
        // a file with only some of the fields is read, the rest is "as the app decides"
        let small: PcProfile = serde_json::from_str(r#"{"windows":"win98"}"#).unwrap();
        assert_eq!(small.windows.as_deref(), Some("win98"));
        assert!(small.dependencies.is_empty());
    }
}
