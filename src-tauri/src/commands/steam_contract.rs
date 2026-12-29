//! STEAM-STARTING-1: the app and the page speak the same contract (ADR-013). One course of openings
//! goes through the real `App` and the shell's own step to the page; what comes out as JSON is
//! `ui/src/lib/steamOpening.contract.json`. The page's test (`steamOpening.contract.test.js`) feeds
//! that file to the page's module, and checks the calls in it, which are made here in return.
//! The closed lists of names (failure kinds, setup steps, states, wait lines) are in
//! `ui/src/lib/steam.contract.json`, read by `steam.contract.test.js`.
//! After a wanted change: `VURETRO_WRITE_CONTRACT=1 cargo test ... contract`, then the page's test.

use super::steam::{for_page, status_for_page};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vuretro_core::paths::Paths;
use vuretro_core::ports::SteamHost;
use vuretro_core::service::App;
use vuretro_core::steam::{IssueKind, SetupStep, SteamIssue, SteamState, SteamStatus};
use vuretro_core::steam_library::SteamGame;
use vuretro_core::steam_opening::*;
use vuretro_core::steam_play::{
    Clock, LINE_STEAM_LAUNCHING, LINE_STEAM_SIGN_IN, LINE_STEAM_STARTING,
};
use vuretro_library::adapters::{FsCatalog, FsLocator, JsonStore, ProcessLauncher};

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ui/src/lib/steamOpening.contract.json"
);
const NAMES_FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../ui/src/lib/steam.contract.json"
);
const LOG: &str = "/Users/me/logs/steam.log";

const UP: WindowLook = WindowLook {
    there: WindowThere::No,
    helper: true,
    odd: false,
    update: false,
    steam: true,
    server: true,
};
const GONE: WindowLook = WindowLook {
    helper: false,
    steam: false,
    server: false,
    ..UP
};
const WINDOW: WindowLook = WindowLook {
    there: WindowThere::Yes,
    ..UP
};
const UNREADABLE: WindowLook = WindowLook {
    there: WindowThere::CannotTell,
    ..UP
};

struct Mac {
    now: Duration,
    state: SteamState,
    look: WindowLook,
    answer: Result<Started, SteamIssue>,
}

/// A Steam and a clock that only the test moves.
#[derive(Clone)]
struct Fake(Arc<Mutex<Mac>>);

impl Clock for Fake {
    fn now(&self) -> Duration {
        self.0.lock().unwrap().now
    }
    fn sleep(&self, d: Duration) {
        self.0.lock().unwrap().now += d;
    }
}

impl SteamHost for Fake {
    fn status(&self) -> SteamStatus {
        SteamStatus {
            available: true,
            state: self.0.lock().unwrap().state,
            games: 0,
        }
    }
    fn open_started(&self) -> Result<Started, SteamIssue> {
        self.0.lock().unwrap().answer.clone()
    }
    fn uninstall_started(&self, _app_id: u32) -> Result<Started, SteamIssue> {
        self.open_started()
    }
    fn games(&self) -> Vec<SteamGame> {
        vec![SteamGame {
            app_id: 570,
            name: "Dota 2".into(),
            install_dir: "/data/dota".into(),
            size: 1,
            installed: true,
        }]
    }
    fn window_look(&self, _ask: &WindowAsk) -> WindowLook {
        self.0.lock().unwrap().look
    }
    fn steam_there(&self) -> bool {
        self.0.lock().unwrap().look.steam
    }
    fn log_path(&self) -> Option<String> {
        Some(LOG.into())
    }
}

struct Course {
    app: App,
    mac: Fake,
    /// `[what happened, what the page gets]`.
    told: Vec<Value>,
}

impl Course {
    fn new() -> Course {
        let mac = Fake(Arc::new(Mutex::new(Mac {
            now: Duration::ZERO,
            state: SteamState::Stopped,
            look: GONE,
            answer: Ok(Started::HANDED_OVER),
        })));
        let app = app()
            .with_steam(Box::new(mac.clone()))
            .with_steam_clock(Box::new(mac.clone()));
        app.steam_tick();
        Course {
            app,
            mac,
            told: Vec::new(),
        }
    }

    fn mac(&self, state: SteamState, look: WindowLook) {
        let mut mac = self.mac.0.lock().unwrap();
        (mac.state, mac.look) = (state, look);
    }

    fn answer(&self, answer: Result<Started, SteamIssue>) {
        self.mac.0.lock().unwrap().answer = answer;
    }

    /// `secs` pass, with every look that is due.
    fn wait(&self, secs: u64) {
        let end = self.mac.now() + Duration::from_secs(secs);
        loop {
            let next = self.app.steam_opening_tick().next;
            let left = end - self.mac.now();
            self.mac.sleep(next.map_or(left, |n| n.min(left)));
            if left.is_zero() {
                return;
            }
        }
    }

    fn tell(&mut self, what: &str) {
        let status = status_for_page(self.app.steam_status(), Some(Path::new("/Users/me")));
        let ms = self.mac.now().as_millis() as u64;
        self.told
            .push(json!({"what": what, "ms": ms, "status": status}));
    }

    /// A call of the page, as it stands in the file.
    fn call(&self, call: &Value) {
        assert_eq!(call["cmd"], "steam_sign_shown");
        let args = call["args"].as_object().unwrap();
        assert_eq!(args.keys().collect::<Vec<_>>(), ["id", "sign"]);
        self.app.steam_sign_shown(
            serde_json::from_value(args["sign"].clone()).unwrap(),
            serde_json::from_value(args["id"].clone()).unwrap(),
        );
    }
}

/// The app without Steam. Its folder does not exist, and nothing here makes it.
fn app() -> App {
    let paths = Paths::new(std::env::temp_dir().join("vuretro-contract-no-such-folder"));
    App::new(
        paths.clone(),
        Box::new(JsonStore::new(paths.clone())),
        Box::new(FsCatalog::new(paths.clone())),
        Box::new(FsLocator::new(paths.clone())),
        Box::new(ProcessLauncher::new(paths)),
    )
}

fn cold(engine: StartEngine) -> Result<Started, SteamIssue> {
    Ok(Started { cold: true, engine })
}

#[test]
fn the_contract_file_is_what_the_app_says_and_takes_what_the_page_says() {
    use SteamState::*;
    let file: Value = serde_json::from_str(&std::fs::read_to_string(FILE).unwrap()).unwrap();
    let calls = file["calls"].as_array().unwrap();
    let mut c = Course::new();

    c.tell("stopped");
    c.answer(cold(StartEngine::Leftover));
    c.app.open_steam().unwrap();
    c.mac(Starting, UP);
    c.tell("opening");
    c.wait(120);
    c.tell("slow");
    c.wait(180);
    c.mac(SignedOut, UP);
    c.tell("noWindow");
    c.call(&calls[0]);
    c.tell("the failure was closed");
    c.mac(SignedOut, WINDOW);
    c.wait(3);
    c.tell("late window, the notice is due");
    c.call(&calls[1]);
    c.tell("the notice was shown");
    c.mac(Stopped, GONE);
    c.wait(14);
    c.tell("Steam is gone");

    c.mac(Ready, UP);
    c.app.steam_tick();
    c.answer(Ok(Started::HANDED_OVER));
    c.app.steam_uninstall_game("steam:570").unwrap();
    c.tell("quiet, uninstall");
    c.wait(3);
    c.tell("opening, uninstall");
    c.mac(Ready, WINDOW);
    c.wait(1);
    c.tell("window");

    c.mac(Stopped, GONE);
    c.app.steam_tick();
    c.answer(Err(
        SteamIssue::new(IssueKind::SteamDidNotStart).with_log(LOG)
    ));
    let refused = c.app.open_steam().unwrap_err();
    c.tell("closed");

    c.answer(cold(StartEngine::Other));
    c.app.open_steam().unwrap();
    c.mac(SignedOut, UNREADABLE);
    c.tell("opening again");
    c.wait(61);
    c.tell("unknown, the notice is due");

    let made = json!({
        "about": "Made by src-tauri/src/commands/steam_contract.rs; read by steamOpening.contract.test.js. `calls` are the page's.",
        "told": c.told,
        "rejected": for_page(refused, Some(Path::new("/Users/me"))),
        "noSteam": status_for_page(app().steam_status(), None),
        "calls": calls,
    });
    if std::env::var_os("VURETRO_WRITE_CONTRACT").is_some() {
        std::fs::write(FILE, serde_json::to_string_pretty(&made).unwrap() + "\n").unwrap();
        return;
    }
    assert_eq!(made, file, "see the head of this file");
}

/// Every value of an enum, from one list written by hand. The `match` has no `_`: a new value does
/// not compile until it is in the list, and then `steam.contract.test.js` asks what the page says.
macro_rules! every {
    ($kind:ident: $($value:ident),+ $(,)?) => {{
        let listed = |v: $kind| match v {
            $($kind::$value => v,)+
        };
        [$(listed($kind::$value)),+]
    }};
}

pub(super) use every;

#[test]
fn the_names_the_page_knows_are_the_ones_the_app_sends() {
    let kinds = every!(IssueKind: NotMac, Busy, NotSetUp, NoSpace, EngineDownload,
        InstallerDownload, InstallerUnverified, InstallFailed, SteamDidNotStart, NoWindow,
        NotReady, NotSignedIn, NotInstalled, GameDidNotStart, Cancelled, Other);
    let steps = every!(SetupStep: Space, Engine, Prefix, Windows10, Download, Install, FirstStart);
    let states = every!(SteamState: Unavailable, NotSetUp, Incomplete, SettingUp, Stopped,
        Starting, SignedOut, Ready, Stopping);
    let made = json!({
        "about": "Made by src-tauri/src/commands/steam_contract.rs; read by steam.contract.test.js.",
        "kinds": kinds,
        "steps": steps,
        "states": states,
        "waitLines": [LINE_STEAM_STARTING, LINE_STEAM_SIGN_IN, LINE_STEAM_LAUNCHING],
    });
    if std::env::var_os("VURETRO_WRITE_CONTRACT").is_some() {
        std::fs::write(
            NAMES_FILE,
            serde_json::to_string_pretty(&made).unwrap() + "\n",
        )
        .unwrap();
        return;
    }
    let file: Value = serde_json::from_str(&std::fs::read_to_string(NAMES_FILE).unwrap()).unwrap();
    assert_eq!(made, file, "see the head of this file");
}

#[test]
fn the_command_of_the_page_is_registered() {
    let main = include_str!("../main.rs");
    assert!(main.lines().any(|l| l.trim() == "steam_sign_shown,"));
}
