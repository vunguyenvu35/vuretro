//! One start of Steam at a time (DEF-034, REQ-STEAMPATCH-39; tech design DEF-034 section 4). Open
//! Steam, Uninstall in Steam and Play take the one turn before the engine is chosen and keep it
//! until the started `steam.exe` is followed, or the start failed. A second press waits here.

use super::SteamAdapter;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How often a request that waits for its turn looks whether it was stopped.
const STOP_POLL: Duration = Duration::from_millis(100);

/// The turn, and what the cold starts so far were.
#[derive(Default)]
pub(super) struct Starting {
    state: Mutex<State>,
    freed: Condvar,
    closings: Mutex<Closings>,
}

/// The closings of Steam (quit, Remove Steam). A start that sees the count change gives up; a
/// count, since a flag would be cleared before a waiting start looks. It goes up when a close
/// begins and when it ends, so a start that comes in between gives up too.
#[derive(Default)]
struct Closings {
    count: u64,
    running: u32,
}

/// Steam is being closed, until this is dropped.
pub(super) struct Closing<'a>(&'a Starting);

impl Drop for Closing<'_> {
    fn drop(&mut self) {
        let mut c = self.0.closings();
        c.count += 1;
        c.running -= 1;
    }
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

    fn closings(&self) -> MutexGuard<'_, Closings> {
        self.closings.lock().unwrap_or_else(|e| e.into_inner())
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
    /// Noted by a request to start Steam when it comes: `closed_since` then says whether Steam
    /// was closed after it, or is being closed, so it must give up.
    pub(super) fn closings(&self) -> u64 {
        self.starting.closings().count
    }

    pub(super) fn closed_since(&self, noted: u64) -> bool {
        let c = self.starting.closings();
        c.running > 0 || c.count != noted
    }

    /// Steam is being closed, until the answer is dropped: every start under way gives up, and is
    /// given `limit` for it; none begins.
    pub(super) fn stop_starts(&self, limit: Duration) -> Closing<'_> {
        {
            let mut c = self.starting.closings();
            c.count += 1;
            c.running += 1;
        }
        let closing = Closing(&self.starting);
        let end = Instant::now() + limit;
        let mut state = self.starting.state();
        while state.taken {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            state = self
                .starting
                .freed
                .wait_timeout(state, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        closing
    }

    /// Whether a start of Steam is under way.
    pub(super) fn start_under_way(&self) -> bool {
        self.starting.state().taken
    }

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
