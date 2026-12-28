//! The setup's steps (tech design 3.1) for `vuretro_core::steam::run_plan`: free space, the
//! Sikarugir engine, the prefix (sandboxed: no `z:`, real user folders), Windows 10 checked in
//! `system.reg`, Valve's installer fetched and checked against the pinned list (ADR-009), the
//! silent install from inside `C:`, and the first start until Steam's UI process runs.

use super::command::{self, Action, SteamArg};
use super::{guard, log, EngineChoice, SteamAdapter, INSTALLER_MAX, INSTALLER_URL};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use vuretro_core::steam::{space_verdict, IssueKind, PlanStep, SetupRecord, SetupWork, SteamIssue};

/// The line of `system.reg` that says the prefix is Windows 10 (as E1 read it).
const WINDOWS_10: &str = "\"ProductName\"=\"Microsoft Windows 10\"";

/// One run of the setup.
pub struct Setup<'a> {
    pub a: &'a SteamAdapter,
    pub record: SetupRecord,
    pub cancel: &'a AtomicBool,
    /// The closings of Steam when the setup began (`closed_since`).
    pub noted: u64,
    /// The engine of the Steam prefix (Steam's copy or the stock one), once resolved.
    pub choice: Option<EngineChoice>,
    /// The stock engine's Wine, once fetched (the template prefix is made from it).
    pub stock: Option<PathBuf>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `  40%` (a line of the engine's download) as a number.
fn percent_of(line: &str) -> Option<u8> {
    line.trim()
        .strip_suffix('%')?
        .trim()
        .parse::<u8>()
        .ok()
        .filter(|p| *p <= 100)
}

impl Setup<'_> {
    /// The person pressed Stop.
    fn stopped(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    fn issue(&self, kind: IssueKind) -> SteamIssue {
        SteamIssue::new(kind).with_log(self.a.setup_log().to_string_lossy())
    }

    fn note(&self, line: &str) {
        log::line(&self.a.setup_log(), line);
    }

    /// The stock engine's Wine (it is on the Mac once the `engine` step is done).
    fn stock_wine(&mut self) -> Result<PathBuf, SteamIssue> {
        if let Some(w) = &self.stock {
            return Ok(w.clone());
        }
        let w = self
            .a
            .sys
            .engine_wine()
            .ok_or_else(|| self.issue(IssueKind::EngineDownload))?;
        self.stock = Some(w.clone());
        Ok(w)
    }

    /// The engine of the Steam prefix (STEAM-TRAY-1): resolved once per setup run, its line in
    /// the setup log.
    fn choice(&mut self) -> Result<EngineChoice, SteamIssue> {
        if let Some(c) = &self.choice {
            return Ok(c.clone());
        }
        let stock = self.stock_wine()?;
        let c = self.a.engine_for(&stock);
        self.note(&c.log_line());
        self.choice = Some(c.clone());
        Ok(c)
    }

    /// The Wine of the Steam prefix's processes.
    fn wine(&mut self) -> Result<PathBuf, SteamIssue> {
        self.choice().map(|c| c.wine)
    }

    fn installer_dir(&self) -> PathBuf {
        self.a.prefix().join("drive_c").join("steamsetup")
    }

    fn run_wine(&mut self, action: Action, limit: std::time::Duration) -> Result<(), String> {
        let wine = self
            .wine()
            .map_err(|_| "the engine is missing".to_string())?;
        let machine = self.a.sys.machine();
        let built = command::build(&self.a.paths, &wine, machine, action);
        // Stop while it runs: the Steam prefix's server is stopped (tech design 3.1)
        let kill = command::build(&self.a.paths, &wine, machine, Action::ServerKill);
        self.a.sys.run(
            &built,
            limit,
            &self.a.setup_log(),
            Some((self.cancel, &kill)),
        )
    }

    fn engine(&mut self, percent: &dyn Fn(Option<u8>)) -> Result<(), SteamIssue> {
        let log = self.a.setup_log();
        let got = self.a.sys.fetch_engine(
            &|line| match percent_of(line) {
                Some(p) => percent(Some(p)),
                None => log::line(&log, line.trim()),
            },
            self.cancel,
        );
        match got {
            Ok(w) => {
                self.stock = Some(w);
                self.choice = None;
                // Steam's copy is made here, so the next steps already run on it
                self.choice().map(|_| ())
            }
            Err(_) if self.stopped() => Err(SteamIssue::new(IssueKind::Cancelled)),
            Err(e) => {
                self.note(&format!("the engine could not be fetched: {e}"));
                Err(self.issue(IssueKind::EngineDownload))
            }
        }
    }

    fn prefix(&mut self) -> Result<(), SteamIssue> {
        // the template is the stock engine's: the copy's path would make a second template
        let wine = self.stock_wine()?;
        let prefix = self.a.prefix();
        // the one builder's environment (WINEDEBUG, DLL overrides, machine), less WINEPREFIX,
        // which `make_prefix` sets itself
        let env: Vec<(String, String)> = command::build(
            &self.a.paths,
            &wine,
            self.a.sys.machine(),
            Action::ServerWait,
        )
        .env
        .into_iter()
        .filter(|(k, _)| k != "WINEPREFIX")
        .collect();
        let log = self.a.setup_log();
        let made = self
            .a
            .sys
            .make_prefix(&wine, &prefix, &env, &|l| log::line(&log, l))
            .and_then(|()| super::super::wine_installer::sandbox_prefix(&prefix));
        if self.stopped() {
            return Err(SteamIssue::new(IssueKind::Cancelled));
        }
        made.map_err(|e| {
            self.note(&format!("the Windows of Steam could not be made: {e}"));
            self.issue(IssueKind::InstallFailed)
        })
    }

    fn windows10(&mut self) -> Result<(), SteamIssue> {
        let limit = self.a.timing.windows10;
        if let Err(e) = self.run_wine(Action::SetWindows10, limit) {
            if self.stopped() {
                return Err(SteamIssue::new(IssueKind::Cancelled));
            }
            self.note(&format!("winecfg /v win10 failed: {e}"));
        }
        // Wine writes its registry when the server ends
        let _ = self.run_wine(Action::ServerWait, limit);
        if self.stopped() {
            return Err(SteamIssue::new(IssueKind::Cancelled));
        }
        let reg = guard::read_text(&self.a.prefix().join("system.reg"), &self.a.steam_root())
            .unwrap_or_default();
        if reg.contains(WINDOWS_10) {
            Ok(())
        } else {
            self.note("the Windows of Steam does not say Windows 10");
            Err(self.issue(IssueKind::InstallFailed))
        }
    }

    /// The installer's bytes: a saved copy that is the file of a pin, else Valve's server.
    fn installer_bytes(&self) -> Result<Vec<u8>, SteamIssue> {
        for pin in &self.a.pins {
            if let Some(bytes) = super::super::wine_installer::saved_copy(&self.a.paths, pin)
                .and_then(|p| guard::read_bytes(&p, &self.a.steam_root()))
            {
                self.note("using the saved copy of the Steam installer");
                return Ok(bytes);
            }
        }
        self.a
            .sys
            .fetch(INSTALLER_URL, INSTALLER_MAX, self.cancel)
            .map_err(|e| {
                if self.stopped() {
                    return SteamIssue::new(IssueKind::Cancelled);
                }
                self.note(&format!("the Steam installer could not be downloaded: {e}"));
                self.issue(IssueKind::InstallerDownload)
            })
    }

    fn download(&mut self) -> Result<(), SteamIssue> {
        let _ = std::fs::remove_dir_all(self.installer_dir());
        let bytes = self.installer_bytes()?;
        let hash = sha256_hex(&bytes);
        if bytes.len() as u64 > INSTALLER_MAX || !self.a.pins.contains(&hash) {
            // the hash goes to the log only, never to the page
            self.note(&format!(
                "the Steam installer is not one of the pinned files ({} bytes, SHA-256 {hash}): not run",
                bytes.len()
            ));
            return Err(self.issue(IssueKind::InstallerUnverified));
        }
        let dir = self.installer_dir();
        std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(dir.join("SteamSetup.exe"), &bytes))
            .map_err(|e| {
                self.note(&format!("the Steam installer could not be saved: {e}"));
                let _ = std::fs::remove_dir_all(&dir);
                self.issue(IssueKind::InstallFailed)
            })?;
        self.record.installer_sha256 = Some(hash);
        self.a.write_record(&self.record).map_err(|e| {
            self.note(&format!("state.json could not be written: {e}"));
            self.issue(IssueKind::Other)
        })
    }

    fn install(&mut self) -> Result<(), SteamIssue> {
        let present = self.installer_dir().join("SteamSetup.exe").is_file();
        let ran = if present {
            let limit = self.a.timing.install;
            self.run_wine(Action::Install, limit)
        } else {
            Err("the installer is not there".into())
        };
        let _ = std::fs::remove_dir_all(self.installer_dir());
        if self.stopped() {
            return Err(SteamIssue::new(IssueKind::Cancelled));
        }
        if let Err(e) = ran {
            self.note(&format!("the Steam installer failed: {e}"));
        }
        if command::steam_dir(&self.a.prefix())
            .join("steam.exe")
            .is_file()
        {
            Ok(())
        } else {
            self.note("the Steam installer left no steam.exe");
            Err(self.issue(IssueKind::InstallFailed))
        }
    }

    fn first_start(&mut self) -> Result<(), SteamIssue> {
        let engine = self.choice()?;
        let steam_log = self.a.steam_log();
        let with_steam_log = |kind| SteamIssue::new(kind).with_log(steam_log.to_string_lossy());
        // a start like any other (DEF-034): one at a time, given up when the setup is stopped or
        // Steam is closed, and a quit waits for that
        let given_up = || self.stopped() || self.a.closed_since(self.noted);
        let cancelled = || Err(SteamIssue::new(IssueKind::Cancelled));
        let Some(turn) = self.a.turn_to_start(&given_up) else {
            return cancelled();
        };
        match self.a.start_unless(&engine, SteamArg::Plain, &given_up) {
            Ok(true) => turn.started(true),
            Ok(false) => {}
            Err(_) if given_up() => return cancelled(),
            Err(e) => {
                self.note(&format!("Steam could not be started: {e}"));
                return Err(with_steam_log(IssueKind::SteamDidNotStart));
            }
        }
        // Steam is followed: only its window is waited for
        drop(turn);
        let t = self.a.timing;
        let started = Instant::now();
        let mut gone_since: Option<Instant> = None;
        loop {
            if given_up() {
                return cancelled();
            }
            let p = self.a.probe();
            if p.steam && p.helper {
                self.note(&format!(
                    "Steam's window process is up after {} s",
                    started.elapsed().as_secs()
                ));
                return Ok(());
            }
            if p.steam {
                gone_since = None;
            } else if gone_since.get_or_insert_with(Instant::now).elapsed() >= t.early_end {
                self.note("Steam ended right after it started");
                return Err(with_steam_log(IssueKind::SteamDidNotStart));
            }
            if started.elapsed() >= t.first_start {
                self.note("Steam's window process did not come up in time");
                return Err(with_steam_log(IssueKind::NoWindow));
            }
            std::thread::sleep(t.poll);
        }
    }
}

impl SetupWork for Setup<'_> {
    fn run(&mut self, step: &PlanStep, percent: &dyn Fn(Option<u8>)) -> Result<(), SteamIssue> {
        let name = serde_json::to_value(step.shown())
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        self.note(&format!("step: {name}"));
        match step {
            PlanStep::Space => {
                let free = self.a.sys.free_space(&self.a.paths.native_dir());
                space_verdict(free, self.a.sys.engine_wine().is_some()).inspect_err(|_| {
                    self.note(&format!("not enough free space: {free:?} bytes free"));
                })?;
                // state.json comes first: nothing is made in native/steam before it (D3)
                self.a.write_record(&self.record).map_err(|e| {
                    self.note(&format!("state.json could not be written: {e}"));
                    self.issue(IssueKind::Other)
                })
            }
            PlanStep::Engine => self.engine(percent),
            PlanStep::Prefix => self.prefix(),
            // none in the MVP (DE Q-22); a verb would run here, before Windows 10
            PlanStep::Winetricks(verb) => {
                self.note(&format!("winetricks {verb}: not part of this setup"));
                Ok(())
            }
            PlanStep::Windows10 => self.windows10(),
            PlanStep::Download => self.download(),
            PlanStep::Install => self.install(),
            PlanStep::FirstStart => self.first_start(),
        }
    }

    fn record(&mut self, mark: &str) -> Result<(), SteamIssue> {
        if !self.record.done.iter().any(|m| m == mark) {
            self.record.done.push(mark.to_string());
        }
        self.a.write_record(&self.record).map_err(|e| {
            self.note(&format!("state.json could not be written: {e}"));
            self.issue(IssueKind::Other)
        })
    }
}

/// Whether `prefix` has its registry (a prefix that lost it is made again).
pub fn has_registry(prefix: &Path) -> bool {
    prefix.join("system.reg").is_file()
}
