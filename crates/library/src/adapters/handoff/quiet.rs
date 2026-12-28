//! Which programs never did any work since the launcher ended (tech design PC-HANDOFF-1, section 9,
//! option B). A leftover that only sits there would keep "Playing" on for ever; a game that was
//! played does work, and then it counts as busy for the rest of its life, however long it is paused.

use super::Key;
use crate::adapters::wine_procs::ProcSys;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// How long everything that keeps the session open must have been quiet, in a row.
pub const LET_GO: Duration = Duration::from_secs(600);
/// The processor time is taken once in this time; the first one of a program is not judged, because
/// starting is work too.
const MINUTE: Duration = Duration::from_secs(60);
/// A program is busy from this share of one core on: one hundredth.
const SHARE: u32 = 100;
/// A program that had used more than this when it was first seen was played already.
const PLAYED: Duration = Duration::from_secs(60);
/// It was also played when it had used `SHARE` of the time since Play, and at least this: an
/// ordinary start is no work.
const STARTED: Duration = Duration::from_secs(6);
/// The least width and height, in points, of a window that a person can use.
const WINDOW: (f64, f64) = (200.0, 150.0);

/// The processes that show a window now, on any layer: a full-screen game is not on layer 0. One
/// that did is busy for life, because a game can wait for a click and do next to nothing. `None`:
/// the list cannot be read.
fn with_a_window(sys: &dyn ProcSys) -> Option<HashSet<u32>> {
    let mut all = sys.mac_windows()?;
    all.retain(|w| w.on_screen && w.alpha > 0.0 && w.width >= WINDOW.0 && w.height >= WINDOW.1);
    Some(all.into_iter().map(|w| w.pid).collect())
}

struct Usage {
    first: Duration,
    at: Duration,
    /// `None`: it could not be read.
    used: Option<Duration>,
    busy: bool,
}

/// What is known of the programs that keep the session open. All times are the session's own.
#[derive(Default)]
pub struct Quiet {
    programs: HashMap<Key, Usage>,
    /// Where the running minute began.
    minute: Duration,
    /// Since when all of them have been quiet.
    since: Duration,
}

impl Quiet {
    /// Whether these are the programs that are measured.
    pub fn knows(&self, held: &[Key]) -> bool {
        self.programs.len() == held.len() && held.iter().all(|k| self.programs.contains_key(k))
    }

    /// Other programs than before keep the session open: the count starts again. What is known of
    /// those that stay is kept. `since_play`: the time since Play.
    pub fn restart(
        &mut self,
        sys: &dyn ProcSys,
        held: &[Key],
        now: Duration,
        since_play: Duration,
    ) {
        self.programs.retain(|k, _| held.contains(k));
        let shown = with_a_window(sys).unwrap_or_default();
        for k in held {
            let used = sys.cpu_time(k.0, k.1);
            if let Some(usage) = self.programs.get_mut(k) {
                // a part of a minute: busy when it did the work of a whole one
                usage.take(used, now, MINUTE);
                usage.busy |= shown.contains(&k.0);
                continue;
            }
            let played = |used| used > PLAYED || (used >= STARTED && used * SHARE >= since_play);
            let busy = shown.contains(&k.0) || used.is_some_and(played);
            let usage = Usage {
                first: now,
                at: now,
                used,
                busy,
            };
            self.programs.insert(*k, usage);
        }
        self.minute = now;
        self.since = now;
    }

    /// The count starts again, for the same programs.
    pub fn recount(&mut self, now: Duration) {
        self.since = now;
    }

    /// At the end of each minute: whether all of them were quiet in it. `None`: it is not over.
    pub fn minute(&mut self, sys: &dyn ProcSys, now: Duration) -> Option<bool> {
        if now < self.minute + MINUTE {
            return None;
        }
        // on the minute, but for a look that came more than one late
        self.minute = if now < self.minute + 2 * MINUTE {
            self.minute + MINUTE
        } else {
            now
        };
        // a game that is played needs no look at the windows
        let shown = match self.programs.values().all(|usage| usage.busy) {
            true => None,
            false => with_a_window(sys),
        };
        let mut quiet = shown.is_some();
        for ((pid, start), usage) in &mut self.programs {
            let judged = usage.take(sys.cpu_time(*pid, *start), now, Duration::ZERO);
            usage.busy |= shown.as_ref().is_some_and(|s| s.contains(pid));
            quiet &= judged && !usage.busy;
        }
        if !quiet {
            self.since = self.minute;
        }
        Some(quiet)
    }

    /// Since when everything has been quiet, once that is long enough.
    pub fn long_enough(&self, now: Duration) -> Option<Duration> {
        (now >= self.since + LET_GO).then_some(self.since)
    }
}

impl Usage {
    /// Take the time used until now; whether the time since the last one could be judged. `at_least`:
    /// the time its share is taken of, when less has passed.
    fn take(&mut self, used: Option<Duration>, now: Duration, at_least: Duration) -> bool {
        let judged = match (self.used, used) {
            (Some(before), Some(used)) if self.at >= self.first + MINUTE => {
                let passed = now.saturating_sub(self.at).max(at_least);
                self.busy |= used.saturating_sub(before) * SHARE >= passed;
                true
            }
            _ => false,
        };
        self.used = used;
        self.at = now;
        judged
    }
}
