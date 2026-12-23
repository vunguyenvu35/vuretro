//! The one command builder of the Steam path (tech design 3.2): every Wine process of Steam's
//! setup and of Steam itself is made here. The program is the engine's own `bin/wine` or
//! `bin/wineserver`, by its absolute path, started directly: never a shell, `env`, `nohup`,
//! `open` or anything under `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`, whose start strips the
//! `DYLD_*` variables the engine needs (SIP, RULE-WINE-21). The arguments come from a closed
//! list: nothing can carry `-login` or free text (REQ-STEAM-08).

use std::path::{Path, PathBuf};
use std::process::Command;
use vuretro_core::paths::Paths;

/// Steam's program, as Windows sees it.
pub const STEAM_EXE: &str = r"C:\Program Files (x86)\Steam\steam.exe";
/// The installer's copy inside the prefix (there is no `z:` drive).
pub const INSTALLER_EXE: &str = r"C:\steamsetup\SteamSetup.exe";

/// What `steam.exe` is asked (the closed list).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SteamArg {
    /// No flag: the main window (Open Steam, the first start).
    Plain,
    /// `-silent` (Play, slice 3).
    Silent,
    /// `-shutdown`.
    Shutdown,
    /// `-applaunch <appid>` (slice 3).
    AppLaunch(u32),
    /// `-- steam://uninstall/<appid>` (slice 2; the URL handler's form).
    Uninstall(u32),
}

/// A process of the Steam path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `wine winecfg /v win10` (exactly as E1).
    SetWindows10,
    /// `wine C:\steamsetup\SteamSetup.exe /S`.
    Install,
    /// `wine C:\Program Files (x86)\Steam\steam.exe [arg]`.
    Steam(SteamArg),
    /// `wineserver -k` for the Steam prefix only.
    ServerKill,
    /// `wineserver -w` for the Steam prefix only.
    ServerWait,
    /// `wine reg query HKCU\Software\Valve\Steam\ActiveProcess /v ActiveUser` (Play, slice 3):
    /// whether someone is signed in. Its output is the account's ID: it is read into memory only
    /// (`SteamSys::query`), never into a log.
    RegQueryActiveUser,
    /// `wine reg add "HKCU\Software\Wine\AppDefaults\<exe>\Mac Driver" /v <value> /t REG_SZ /d <data> /f`
    /// (STEAM-TRAY-1, STEAM-DOCK-2, ADR-012): read by the app's patched Mac driver; the stock driver ignores it.
    SetAppDefault(AppExe, AppDefault),
}

/// The programs a Mac Driver value is written for (the closed list).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppExe {
    /// `steam.exe`: Steam's own process, which owns its tray icon (DE trial traces).
    Steam,
    /// `steamwebhelper.exe`: the program that shows Steam's windows and owns its Dock icon.
    SteamWebHelper,
}

impl AppExe {
    pub fn name(self) -> &'static str {
        match self {
            AppExe::Steam => "steam.exe",
            AppExe::SteamWebHelper => "steamwebhelper.exe",
        }
    }
}

/// The Mac Driver values of the patched `winemac.so`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppDefault {
    /// No Dock icon for the program (D1).
    ShowInDock,
    /// No menu-bar item for the program's tray icons (P-a2).
    ShowTrayIcon,
    /// In the Dock only while the program has a window (STEAM-DOCK-2, D3). A driver that does not
    /// know the name ignores it, and the icon stays; `ShowInDock` is never written for the helper.
    DockWhileWindow,
}

impl AppDefault {
    pub fn name(self) -> &'static str {
        match self {
            AppDefault::ShowInDock => "ShowInDock",
            AppDefault::ShowTrayIcon => "ShowTrayIcon",
            AppDefault::DockWhileWindow => "DockWhileWindow",
        }
    }

    /// The data written: `n` turns something off, `y` opts in.
    pub fn data(self) -> &'static str {
        match self {
            AppDefault::ShowInDock | AppDefault::ShowTrayIcon => "n",
            AppDefault::DockWhileWindow => "y",
        }
    }
}

/// What is written before every start of `steam.exe`, in this order: one constant to change if a
/// later Steam moves its tray icon to another program.
pub const APPDEFAULTS: &[(AppExe, AppDefault)] = &[
    (AppExe::Steam, AppDefault::ShowInDock),
    (AppExe::Steam, AppDefault::ShowTrayIcon),
    (AppExe::SteamWebHelper, AppDefault::DockWhileWindow),
];

/// Wine's per-program settings, under which the Mac Driver values are written (STEAM-TRAY-1).
pub const APPDEFAULTS_KEY: &str = r"HKCU\Software\Wine\AppDefaults";

/// The registry key Steam keeps its running state in, and the value that names the account.
pub const ACTIVE_PROCESS_KEY: &str = r"HKCU\Software\Valve\Steam\ActiveProcess";

/// A command, ready to start: what the tests look at, and what `command()` turns into a process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// The working folder (used when it exists).
    pub cwd: PathBuf,
}

/// The Steam prefix of a data folder.
pub fn prefix_of(paths: &Paths) -> PathBuf {
    paths.native_dir().join("steam").join("prefix")
}

/// The folder of Steam's client inside the prefix.
pub fn steam_dir(prefix: &Path) -> PathBuf {
    prefix
        .join("drive_c")
        .join("Program Files (x86)")
        .join("Steam")
}

/// Build the command of `action`, with the engine whose Wine is `wine` and this machine's
/// `(apple_silicon, translated)`.
pub fn build(paths: &Paths, wine: &Path, machine: (bool, bool), action: Action) -> Built {
    let bin = wine.parent().map(Path::to_path_buf).unwrap_or_default();
    let prefix = prefix_of(paths);
    let mut env = super::super::engines::env_for(paths, wine);
    env.extend(super::super::wine_installer::machine_env(
        machine.0,
        machine.1,
        Some(super::super::engines::SIKARUGIR),
    ));
    env.push(("WINEPREFIX".into(), prefix.to_string_lossy().into_owned()));
    env.push((
        "WINEDEBUG".into(),
        super::super::wine_installer::wine_debug("-all"),
    ));
    env.push(("WINEDLLOVERRIDES".into(), "mscoree,mshtml=".into()));
    let strings = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (program, args, cwd) = match action {
        Action::SetWindows10 => (
            wine.to_path_buf(),
            strings(&["winecfg", "/v", "win10"]),
            prefix.join("drive_c"),
        ),
        Action::Install => (
            wine.to_path_buf(),
            strings(&[INSTALLER_EXE, "/S"]),
            prefix.join("drive_c"),
        ),
        Action::Steam(arg) => {
            let mut args = vec![STEAM_EXE.to_string()];
            match arg {
                SteamArg::Plain => {}
                SteamArg::Silent => args.push("-silent".into()),
                SteamArg::Shutdown => args.push("-shutdown".into()),
                SteamArg::AppLaunch(id) => {
                    args.push("-applaunch".into());
                    args.push(id.to_string());
                }
                // the prefix's own URL handler form, `steam.exe -- "%1"` (revision 2026-12-23)
                SteamArg::Uninstall(id) => {
                    args.push("--".into());
                    args.push(format!("steam://uninstall/{id}"));
                }
            }
            (wine.to_path_buf(), args, steam_dir(&prefix))
        }
        Action::RegQueryActiveUser => (
            wine.to_path_buf(),
            strings(&["reg", "query", ACTIVE_PROCESS_KEY, "/v", "ActiveUser"]),
            prefix.join("drive_c"),
        ),
        Action::SetAppDefault(exe, value) => (
            wine.to_path_buf(),
            vec![
                "reg".into(),
                "add".into(),
                format!(r"{APPDEFAULTS_KEY}\{}\Mac Driver", exe.name()),
                "/v".into(),
                value.name().into(),
                "/t".into(),
                "REG_SZ".into(),
                "/d".into(),
                value.data().into(),
                "/f".into(),
            ],
            prefix.join("drive_c"),
        ),
        Action::ServerKill => (
            bin.join("wineserver"),
            strings(&["-k"]),
            paths.native_dir().join("steam"),
        ),
        Action::ServerWait => (
            bin.join("wineserver"),
            strings(&["-w"]),
            paths.native_dir().join("steam"),
        ),
    };
    Built {
        program,
        args,
        env,
        cwd,
    }
}

impl Built {
    /// The process to start (stdin, stdout and stderr are the caller's).
    pub fn command(&self) -> Command {
        let mut c = Command::new(&self.program);
        c.args(&self.args)
            .envs(self.env.iter().map(|(k, v)| (k, v)));
        if self.cwd.is_dir() {
            c.current_dir(&self.cwd);
        }
        c
    }
}
