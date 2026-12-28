//! One start of Steam at a time (DEF-034, REQ-STEAMPATCH-39; tech design DEF-034 section 4). Open
//! Steam, Uninstall in Steam and Play take the one turn before the engine is chosen and keep it
//! until the started `steam.exe` is followed, or the start failed. A second press waits here.

use super::SteamAdapter;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// How often a request that waits for its turn looks whether it was stopped.
const STOP_POLL: Duration = Duration::from_millis(100);

/// The turn, and what the cold starts so far were.
#[derive(Default)]
pub(super) struct Starting {
    state: Mutex<State>,
    freed: Condvar,
}

#[derive(Default)]
struct State {
    taken: bool,
    /// The cold starts that worked, and the number of the last one that was an Open Steam.
    done: u64,
    last_open: u64,
}

impl Starting {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The turn, given back when it is dropped.
pub(super) struct Turn<'a> {
    starting: &'a Starting,
    /// An Open Steam started Steam while this one waited: another Open Steam needs nothing more,
    /// when Steam is still there.
    pub(super) opened_meanwhile: bool,
}

impl Turn<'_> {
    /// Steam was started from cold in this turn; `open`: by Open Steam, so its window shows.
    pub(super) fn started(&self, open: bool) {
        let mut state = self.starting.state();
        state.done += 1;
        if open {
            state.last_open = state.done;
        }
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.starting.state().taken = false;
        self.starting.freed.notify_all();
    }
}

impl SteamAdapter {
    /// Wait for the turn to start Steam. `None`: `stopped` before it came.
    pub(super) fn turn_to_start(&self, stopped: &dyn Fn() -> bool) -> Option<Turn<'_>> {
        let mut state = self.starting.state();
        let before = state.done;
        while state.taken {
            if stopped() {
                return None;
            }
            state = self
                .starting
                .freed
                .wait_timeout(state, STOP_POLL)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        state.taken = true;
        Some(Turn {
            starting: &self.starting,
            opened_meanwhile: state.last_open > before,
        })
    }
}
