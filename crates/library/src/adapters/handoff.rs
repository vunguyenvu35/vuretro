//! When the session of a Windows game is over (tech design PC-HANDOFF-1, sections 2 and 4). A
//! launcher often starts the game and ends: once the process Play started has ended, the session goes
//! on while a program of the game's prefix runs that was not there before Play.
//!
//! Here are the look, the decision, and the ending of what Wine's own stop did not reach. Every time is
//! the session's own clock, which stands still while the Mac sleeps: never the wall clock, nor the
//! age of a process. When in doubt a process is taken for the game.

use super::wine_procs::class::{class_of, Class};
use super::wine_procs::matching::{Rule, Tie, WalkEnd, REGION_LIFETIME_CALLS};
use super::wine_procs::prefix::{tied_now, tied_with};
use super::wine_procs::{ProcInfo, ProcSys, ServerDir};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use vuretro_core::steam_play::Clock;

mod quiet;
#[cfg(test)]
mod tests;

use quiet::Quiet;

/// How long what is not the game is waited for, and how long a new process is given to show its name
/// and its tie.
const PASSING: Duration = Duration::from_secs(5);
/// How often the programs that keep the session open are asked whether they still run.
const FOLLOW: Duration = Duration::from_millis(500);
/// How often a full look is taken while something is waited for.
const WAIT: Duration = Duration::from_millis(250);
/// How often a full look is taken while only an updater or a program in doubt keeps the session
/// open: has the game come?
const SEEK: Duration = Duration::from_secs(2);
/// The region-walk time of one look.
const LOOK_WALK: Duration = Duration::from_millis(500);
/// How long what is left in the prefix is given to go after `wineserver -k`, how often it is looked
/// at, and how long it is given after it was killed.
const LEAVE: Duration = Duration::from_secs(2);
const LEAVE_POLL: Duration = Duration::from_millis(100);
const KILLED: Duration = Duration::from_secs(1);

/// Which process: its PID and its start time.
type Key = (u32, u64);

fn key(p: &ProcInfo) -> Key {
    (p.pid, p.start_time)
}

/// What a look saw.
#[derive(Default)]
struct Seen {
    programs: Vec<Key>,
    updaters: Vec<Key>,
    /// Something is waited for until `PASSING` after the last program.
    passing: bool,
    /// A process is so new that it does not tell yet what it is: it gets its own `PASSING`.
    starting: bool,
    /// A program that was there before Play still runs.
    older: bool,
}

pub struct Handoff {
    sys: Arc<dyn ProcSys>,
    clock: Arc<dyn Clock>,
    prefix: PathBuf,
    tie: Tie,
    /// The Wine processes that were there before Play.
    before: HashSet<Key>,
    first_seen: HashMap<Key, Duration>,
    /// Proven to be another prefix's.
    elsewhere: HashSet<Key>,
    started: Duration,
    /// Whether the process Play started has ended.
    ended: bool,
    /// What keeps the session open.
    held: Vec<Key>,
    /// What is held may be the prefix's or not: no look could be completed.
    in_doubt: bool,
    quiet: Quiet,
    /// Another program than an updater was seen: updaters are only waited for now.
    program_seen: bool,
    /// When the started process or the last program was gone.
    quiet_since: Duration,
    next_check: Duration,
    next_look: Duration,
    older_lives: bool,
    followed: bool,
    /// A program went on after the started process; `sure`: it was the prefix's without a doubt.
    handed_off: bool,
    sure: bool,
    stopped: bool,
    over: bool,
    let_go: bool,
    notes: Vec<String>,
}

impl Handoff {
    /// To be made right before the game is started: the Wine processes that run now are not of this
    /// session. They are remembered by themselves, because a start time says nothing once the wall
    /// clock was set back.
    pub fn new(sys: Arc<dyn ProcSys>, clock: Arc<dyn Clock>, prefix: &Path) -> Handoff {
        let procs = sys.processes();
        let before: HashSet<Key> = procs
            .iter()
            .filter(|p| Rule::Games.takes(p))
            .map(key)
            .collect();
        let started = clock.now();
        Handoff {
            sys,
            clock,
            prefix: prefix.to_path_buf(),
            tie: Tie::new(Rule::Games),
            first_seen: before.iter().map(|k| (*k, started)).collect(),
            before,
            elsewhere: HashSet::new(),
            started,
            ended: false,
            held: Vec::new(),
            in_doubt: false,
            quiet: Quiet::default(),
            program_seen: false,
            quiet_since: started,
            next_check: started,
            next_look: started,
            older_lives: false,
            followed: false,
            handed_off: false,
            sure: false,
            stopped: false,
            over: false,
            let_go: false,
            notes: Vec::new(),
        }
    }

    /// Whether the session is over. To be asked only once the process Play started has ended, and
    /// then again and again (the watch asks every 100 ms).
    pub fn is_over(&mut self) -> bool {
        if self.over {
            return true;
        }
        let now = self.clock.now();
        if !self.ended {
            self.ended = true;
            self.quiet_since = now;
        }
        if self.stopped {
            if !self.held.is_empty() {
                self.quiet_since = now;
            }
            return self.end(self.followed.then_some("stopped"));
        }
        if !self.held.is_empty() {
            if now < self.next_check {
                return false;
            }
            self.next_check = now + FOLLOW;
            let sys = &self.sys;
            self.held.retain(|(pid, start)| sys.alive(*pid, *start));
            if self.held.is_empty() {
                self.quiet_since = now;
            } else {
                if !self.quiet.knows(&self.held) {
                    self.measure_anew(now);
                } else if self.quiet.minute(self.sys.as_ref(), now) == Some(true) {
                    // has something come that nobody knows yet?
                    return self.look(now) || self.lets_go(now);
                }
                if (self.program_seen && !self.in_doubt) || now < self.next_look {
                    return false;
                }
            }
        } else if now < self.next_look {
            return false;
        }
        self.look(now)
    }

    /// Stop was pressed: the session is over as soon as the started process has ended.
    pub fn stop(&mut self) {
        self.stopped = true;
    }

    /// The time from Play until the started process or the last program was gone; what was waited
    /// after that is not in it. `None` while the started process runs.
    pub fn ran_for(&self) -> Option<Duration> {
        let until = if self.held.is_empty() || self.over {
            self.quiet_since
        } else {
            self.clock.now()
        };
        self.ended.then(|| until.saturating_sub(self.started))
    }

    /// Whether a program went on after the started process: then its exit status says nothing.
    pub fn handed_off(&self) -> bool {
        self.handed_off
    }

    /// Whether what is left in the prefix is to be ended now: not while a program from before Play
    /// runs there, but for Stop, which ends everything; and not after letting go.
    pub fn ends_prefix(&self) -> bool {
        !self.let_go && (self.stopped || !self.older_lives)
    }

    /// Whether the session is over only because what runs on never did any work: it is left alone.
    pub fn let_go(&self) -> bool {
        self.let_go
    }

    /// The new lines for the log.
    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    /// After `wineserver -k`: wait until nothing of the prefix is left, and kill what stays. The
    /// game is not the app's own child after a hand-off, and the services of a server that is gone
    /// hear no other server. SIGKILL, because some ignore SIGTERM; each is proven the prefix's again
    /// right before it. The Wine server itself, which saves the registry, is never among them.
    pub fn end_what_is_left(&self) {
        let Some(server) = self.sys.server_dir(&self.prefix) else {
            return;
        };
        let until = self.clock.now() + LEAVE;
        let left = loop {
            let mut procs = self.sys.processes();
            procs.retain(|p| Rule::Games.takes(p) && !self.elsewhere.contains(&key(p)));
            let now = self.clock.now();
            let (tied, _, complete) = self.tied(&server, procs, &Cell::new(LOOK_WALK), now);
            if (tied.is_empty() && complete) || now >= until {
                break tied;
            }
            self.clock.sleep(LEAVE_POLL);
        };
        let mut killed: Vec<Key> = Vec::new();
        for (pid, start) in left.iter().map(key) {
            let mut now = self.sys.processes_of(&[pid]);
            now.retain(|p| key(p) == (pid, start));
            let walk = Cell::new(LOOK_WALK);
            let (ours, _) = tied_now(self.sys.as_ref(), Rule::Games, &server, &now, &walk);
            if !ours.is_empty() && self.sys.signal_if(pid, start, true) {
                killed.push((pid, start));
            }
        }
        let until = self.clock.now() + KILLED;
        while killed
            .iter()
            .any(|(pid, start)| self.sys.alive(*pid, *start))
            && self.clock.now() < until
        {
            self.clock.sleep(LEAVE_POLL / 2);
        }
    }

    fn end(&mut self, why: Option<&str>) -> bool {
        self.over = true;
        if let Some(why) = why {
            self.notes.push(format!("the session ended: {why}"));
        }
        true
    }

    /// Whether everything that keeps the session open was quiet for so long that it is let go. The
    /// quiet time is no play time.
    fn lets_go(&mut self, now: Duration) -> bool {
        // the last look may have found that nothing is held, and wait for a new program
        if self.held.is_empty() {
            return false;
        }
        let Some(since) = self.quiet.long_enough(now) else {
            return false;
        };
        self.quiet_since = since;
        self.let_go = true;
        let left = self.held.len();
        self.end(Some(&format!("{left} quiet programs were left alone")))
    }

    fn measure_anew(&mut self, now: Duration) {
        let played = now.saturating_sub(self.started);
        self.quiet
            .restart(self.sys.as_ref(), &self.held, now, played);
    }

    /// A full look: what keeps the session open now, or that it is over.
    fn look(&mut self, now: Duration) -> bool {
        let mut procs = self.sys.processes();
        procs.retain(|p| Rule::Games.takes(p));
        let there: HashSet<Key> = procs.iter().map(key).collect();
        self.first_seen.retain(|k, _| there.contains(k));
        self.elsewhere.retain(|k| there.contains(k));
        let mut newcomers: HashSet<Key> = HashSet::new();
        for k in &there {
            self.first_seen.entry(*k).or_insert_with(|| {
                newcomers.insert(*k);
                now
            });
        }
        procs.retain(|p| !self.elsewhere.contains(&key(p)));

        let walk = Cell::new(LOOK_WALK);
        let server = self.sys.server_dir(&self.prefix);
        let (tied, untied, complete) = match &server {
            Some(server) => self.tied(server, procs, &walk, now),
            // the prefix cannot be read: as a look that was cut short
            None => (Vec::new(), procs, false),
        };
        let mut seen = self.sort(&tied, now);
        // what was held ended since it was asked
        if !self.held.is_empty() && !self.held.iter().any(|k| there.contains(k)) {
            self.quiet_since = now;
        }
        // a new process without a tie may be the game; what was cut may be a program from before
        let starting = seen.programs.is_empty()
            && untied.iter().any(|p| {
                !self.before.contains(&key(p))
                    && self.is_new(p, now)
                    && !server
                        .as_ref()
                        .is_some_and(|s| self.is_elsewhere(p, s, &walk))
            });
        let maybe_older = !complete
            && untied
                .iter()
                .any(|p| self.before.contains(&key(p)) && is_program(p));
        if !tied.is_empty() && !starting && self.ends(&seen, complete, now) {
            // the table may have kept the arguments of a process's parent: asked anew before the end
            let pids: Vec<u32> = tied.iter().map(|p| p.pid).collect();
            let mut again = self.sys.processes_of(&pids);
            again.retain(|p| tied.iter().any(|q| key(q) == key(p)));
            seen = self.sort(&again, now);
        }
        self.older_lives = seen.older || maybe_older;
        self.program_seen |= !seen.programs.is_empty();
        if self.in_doubt && complete && self.held.iter().any(|k| there.contains(k)) {
            // decided: it was not the prefix's, or it is held again below
            self.handed_off = self.sure;
        }
        self.held = std::mem::take(&mut seen.programs);
        if !self.program_seen {
            self.held.append(&mut seen.updaters);
        }
        self.in_doubt = false;
        if !starting && self.held.is_empty() && self.ends(&seen, complete, now) {
            if !complete {
                // doubt goes to the game: what no look could decide about keeps the session open
                for p in &untied {
                    if !self.before.contains(&key(p)) && is_program(p) {
                        self.held.push(key(p));
                    }
                }
            }
            if self.held.is_empty() {
                return self.end(match complete {
                    false => Some("the look was cut short"),
                    true => self.followed.then_some("no program left"),
                });
            }
            self.in_doubt = true;
        }
        self.next_look = if !self.held.is_empty() {
            now + SEEK
        } else if now < self.quiet_since + PASSING {
            (now + WAIT).min(self.quiet_since + PASSING)
        } else {
            now + WAIT
        };
        if !self.held.is_empty() {
            self.next_check = now + FOLLOW;
            if !self.quiet.knows(&self.held) {
                self.measure_anew(now);
            } else {
                // what has come, or is not decided yet, may be the game; not another prefix's
                let undecided = |p: &ProcInfo| {
                    !complete && !self.in_doubt && !self.before.contains(&key(p)) && is_program(p)
                };
                let mut maybe = untied;
                maybe.retain(|p| newcomers.contains(&key(p)) || undecided(p));
                if tied.iter().any(|p| newcomers.contains(&key(p)))
                    || maybe.iter().any(|p| {
                        !server
                            .as_ref()
                            .is_some_and(|s| self.is_elsewhere(p, s, &walk))
                    })
                {
                    self.quiet.recount(now);
                }
            }
            self.handed_off = true;
            self.sure |= !self.in_doubt;
            if !self.followed {
                self.followed = true;
                self.notes.push(format!(
                    "the launcher ended; following {} programs",
                    self.held.len()
                ));
            }
        }
        false
    }

    /// Whether the session ends with what was `seen`.
    fn ends(&self, seen: &Seen, complete: bool, now: Duration) -> bool {
        let updater_only_passes = self.program_seen || seen.updaters.is_empty();
        let waits = seen.passing || !seen.updaters.is_empty() || !complete;
        seen.programs.is_empty()
            && updater_only_passes
            && !seen.starting
            && (!waits || now >= self.quiet_since + PASSING)
    }

    /// Those of `procs` that are the prefix's, the others, and whether the look was complete. The
    /// tie keeps "not ours" only for a process it takes to be 5 s old: here for one that was first
    /// seen that long ago, whatever its start time says.
    fn tied(
        &self,
        server: &ServerDir,
        procs: Vec<ProcInfo>,
        walk: &Cell<Duration>,
        now: Duration,
    ) -> (Vec<ProcInfo>, Vec<ProcInfo>, bool) {
        let (new, known): (Vec<_>, Vec<_>) = procs.into_iter().partition(|p| self.is_new(p, now));
        let (mut tied, mut untied, mut complete) = (Vec::new(), Vec::new(), true);
        for (procs, age_from) in [(new, 0), (known, u64::MAX)] {
            if procs.is_empty() {
                continue;
            }
            let (ours, whole) =
                tied_with(self.sys.as_ref(), &self.tie, server, &procs, walk, age_from);
            let ours: HashSet<Key> = ours.into_iter().map(key).collect();
            complete &= whole;
            for p in procs {
                if ours.contains(&key(&p)) {
                    tied.push(p);
                } else {
                    untied.push(p);
                }
            }
        }
        (tied, untied, complete)
    }

    fn is_new(&self, p: &ProcInfo, now: Duration) -> bool {
        self.first_seen
            .get(&key(p))
            .is_none_or(|first| now.saturating_sub(*first) < PASSING)
    }

    /// Whether `p` holds the server of another prefix, looked for in the time left.
    fn is_elsewhere(&mut self, p: &ProcInfo, server: &ServerDir, walk: &Cell<Duration>) -> bool {
        let other = |path: &Path| {
            let mut parts = path.components().map(|c| c.as_os_str().to_string_lossy());
            parts.any(|c| c == server.uid_dir())
                && parts
                    .next()
                    .is_some_and(|c| c.starts_with("server-") && c != server.server())
        };
        let mut found = self
            .sys
            .descriptor_paths(p.pid)
            .is_some_and(|paths| paths.iter().any(|path| other(path)));
        if !found && !walk.get().is_zero() {
            let step = self
                .sys
                .region_walk(p.pid, 0, REGION_LIFETIME_CALLS, walk.get(), &other);
            walk.set(walk.get().saturating_sub(step.spent));
            found = step.end == WalkEnd::Hit;
        }
        if found {
            self.elsewhere.insert(key(p));
        }
        found
    }

    /// What the processes of the prefix mean for the session.
    fn sort(&self, tied: &[ProcInfo], now: Duration) -> Seen {
        let mut seen = Seen::default();
        for p in tied {
            if self.before.contains(&key(p)) {
                seen.older |= is_program(p);
                continue;
            }
            let class = class_of(p, self.is_new(p, now));
            if class != class_of(p, false) {
                seen.starting = true;
                continue;
            }
            match class {
                Class::Program => seen.programs.push(key(p)),
                Class::Updater => seen.updaters.push(key(p)),
                Class::Passing => seen.passing = true,
                Class::Service => {}
            }
        }
        seen
    }
}

/// Whether `p` is no helper and no service.
fn is_program(p: &ProcInfo) -> bool {
    matches!(class_of(p, false), Class::Program | Class::Updater)
}
