//! What a dead session left in Steam's Windows (DEF-034; tech design DEF-034 sections 2-4). The
//! engine copy is made unless the prefix is live: its Wine server runs or may run, or Steam is
//! there. A Windows service whose server is gone is ended first, only when it is proven the
//! prefix's now: `matching::Tie` with nothing remembered, repeated right before the signal.
//! Nothing here starts a process.

use super::matching::{classify, is_candidate, program_of, Drives, Kind, Tie, WalkEnd, Walks};
use super::probe::is_wineserver;
use super::{ChildSeen, EngineChoice, ProcInfo, ServerDir, SteamAdapter, SteamSys};
use std::cell::Cell;
use std::path::Path;
use std::time::Duration;

/// A service younger than this is never ended at a cold start.
const ORPHAN_AGE_SECS: u64 = 5;
/// The region-walk time of one cold start, over all its looks.
const LOOK_WALK: Duration = Duration::from_millis(500);
/// Every wait of a cold start together, the making of the copy not counted.
const COLD_START: Duration = Duration::from_secs(7);
/// How long an idle Wine server is given to end by itself, and how often it is looked at.
const SERVER_WAIT: Duration = Duration::from_secs(6);
const SERVER_POLL: Duration = Duration::from_millis(250);
/// How long the ended processes are given to go, all together, and how often they are looked at.
const END_WAIT: Duration = Duration::from_millis(500);
const END_POLL: Duration = Duration::from_millis(50);

/// Whether the prefix's Wine server runs. `Unknown` is treated as `Yes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Server {
    Yes,
    No,
    Unknown,
}

/// The processes proven the prefix's, now.
struct PrefixLook {
    server: Server,
    steam: bool,
    /// A game, Steam's UI or any other program that is not a service.
    programs: bool,
    services: Vec<ProcInfo>,
    /// All of the above.
    tied: Vec<ProcInfo>,
    /// No region walk was cut short: nothing of the prefix can have been missed.
    complete: bool,
}

/// Windows' own background services, from the system folders only.
pub(super) fn is_service(p: &ProcInfo) -> bool {
    let Some(program) = program_of(&p.cmd) else {
        return false;
    };
    let program = program.to_lowercase().replace('/', "\\");
    let Some((dir, name)) = program.rsplit_once('\\') else {
        return false;
    };
    matches!(
        dir,
        r"c:\windows" | r"c:\windows\system32" | r"c:\windows\syswow64"
    ) && matches!(
        name,
        "winedevice.exe"
            | "services.exe"
            | "plugplay.exe"
            | "svchost.exe"
            | "rpcss.exe"
            | "explorer.exe"
            | "conhost.exe"
    )
}

/// Those of `procs` that hold `server` now, with nothing remembered from an earlier look, and
/// whether every walk came to its end. `walk` is the time left for walks.
fn tied_now<'a>(
    sys: &dyn SteamSys,
    server: &ServerDir,
    procs: &'a [ProcInfo],
    walk: &Cell<Duration>,
) -> (Vec<&'a ProcInfo>, bool) {
    let cut = Cell::new(false);
    let regions = |pid: u32, from: u64, max: u32, budget, hit: &dyn Fn(&Path) -> bool| {
        let step = sys.region_walk(pid, from, max, budget, hit);
        walk.set(walk.get().saturating_sub(step.spent));
        if matches!(step.end, WalkEnd::TimeBound | WalkEnd::CallBound) {
            cut.set(true);
        }
        step
    };
    let walks = Walks {
        regions: &regions,
        // one rank for all: every process is looked at, whatever else is tied
        kind: &|_| Kind::Steam,
        others: true,
        budget: walk.get(),
    };
    let tied = Tie::default().ours_with_regions(
        procs,
        Some(server),
        &|pid| sys.descriptor_paths(pid),
        &walks,
        false,
        sys.now_secs(),
    );
    // without time left, a process may not have been walked at all
    (tied, !cut.get() && !walk.get().is_zero())
}

impl SteamAdapter {
    /// Whether the prefix's Wine server is among `procs`. One whose files cannot be read, or a
    /// prefix that cannot be read, may be it; a prefix that is not there has none.
    pub(super) fn server_state(&self, procs: &[ProcInfo]) -> Server {
        let prefix = self.prefix();
        let Some(dir) = self.sys.server_dir(&prefix) else {
            let missing = std::fs::symlink_metadata(&prefix)
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
            return if missing { Server::No } else { Server::Unknown };
        };
        let mut state = Server::No;
        for p in procs.iter().filter(|p| is_wineserver(p)) {
            match self.sys.descriptor_paths(p.pid) {
                Some(paths) if dir.held_by(&paths) => return Server::Yes,
                Some(_) => {}
                // it ended since the list was read
                None if !self.sys.alive(p.pid, p.start_time) => {}
                None => state = Server::Unknown,
            }
        }
        state
    }

    /// What of `procs` is the prefix's, proven now.
    fn prefix_look(&self, procs: &[ProcInfo], walk: &Cell<Duration>) -> PrefixLook {
        let prefix = self.prefix();
        let mut look = PrefixLook {
            server: self.server_state(procs),
            steam: false,
            programs: false,
            services: Vec::new(),
            tied: Vec::new(),
            complete: true,
        };
        let Some(dir) = self.sys.server_dir(&prefix) else {
            return look;
        };
        let drives = Drives::c_only(&prefix);
        // Steam first, for when the walks run out of time
        let mut order: Vec<ProcInfo> = procs
            .iter()
            .filter(|p| is_candidate(&p.cmd))
            .cloned()
            .collect();
        order.sort_by_key(|p| match classify(p, &drives, None) {
            Kind::Steam => 0,
            Kind::Helper => 1,
            _ => 2,
        });
        let (tied, complete) = tied_now(self.sys.as_ref(), &dir, &order, walk);
        look.complete = complete;
        for p in tied {
            look.tied.push(p.clone());
            if classify(p, &drives, None) == Kind::Steam {
                look.steam = true;
            } else if is_service(p) {
                look.services.push(p.clone());
            } else {
                look.programs = true;
            }
        }
        look
    }

    /// Whether nothing of the prefix is left in `procs`: only then an older copy may go.
    pub(super) fn nothing_left(&self, procs: &[ProcInfo]) -> bool {
        let look = self.prefix_look(procs, &Cell::new(LOOK_WALK));
        look.complete && look.tied.is_empty()
    }

    /// The engine for a cold start of Steam, given the stock engine's Wine: what a dead session
    /// left is ended, an idle Wine server is given time to end when there is no copy yet, and the
    /// copy is made unless the prefix is live. `stopped` ends the wait. When Steam runs, only a look.
    pub(super) fn prepare_engine(&self, stock: &Path, stopped: &dyn Fn() -> bool) -> EngineChoice {
        let _one = self.engine_lock.lock().unwrap_or_else(|e| e.into_inner());
        let started = self.clock.now();
        let procs = self.sys.processes();
        if self.probe_of(&procs).steam {
            return self.sys.steam_engine_look(stock);
        }
        let mut notes = Vec::new();
        let way = self.clear_the_way(stock, &procs, stopped, started, &mut notes);
        let ms = self.clock.now().saturating_sub(started).as_millis();
        notes.push(format!(
            "before the start of Steam: {ms} ms added, the copy not counted"
        ));
        *self.cold_notes.lock().unwrap_or_else(|e| e.into_inner()) = notes;
        match way {
            Ok(prune) => self.sys.steam_engine_ensure(stock, prune),
            Err(as_it_is) => as_it_is,
        }
    }

    /// The waits and the ending of `prepare_engine`, within `COLD_START` from `started`:
    /// whether older copies may go with the making of the copy, or, for a live prefix (no copy
    /// may be made), the engine as it is.
    fn clear_the_way(
        &self,
        stock: &Path,
        procs: &[ProcInfo],
        stopped: &dyn Fn() -> bool,
        started: Duration,
        notes: &mut Vec<String>,
    ) -> Result<bool, EngineChoice> {
        let end = started + COLD_START;
        let walk = Cell::new(LOOK_WALK);
        let mut look = self.prefix_look(procs, &walk);
        if !look.steam && look.server != Server::No {
            // waiting helps only when the copy is what is missing
            let as_it_is = self.sys.steam_engine_look(stock);
            let missing = as_it_is.reason.as_deref() == Some(super::NO_COPY);
            if !missing || look.programs || !self.server_leaves(stopped, end) {
                return Err(as_it_is);
            }
            look = self.prefix_look(&self.sys.processes(), &walk);
        }
        if look.steam || look.server != Server::No || stopped() {
            return Err(self.sys.steam_engine_look(stock));
        }
        let orphan = |p: &ProcInfo| self.still_orphan(p, &walk);
        self.end_by_force(&look.services, &orphan, end, END_WAIT, notes);
        let left = |p: &ProcInfo| self.sys.alive(p.pid, p.start_time);
        Ok(look.complete && !look.programs && !look.services.iter().any(left))
    }

    /// Wait for the prefix's Wine server to end by itself. `false`: it did not in time, Steam
    /// came up, or the person stopped it.
    fn server_leaves(&self, stopped: &dyn Fn() -> bool, end: Duration) -> bool {
        let end = end.min(self.clock.now() + SERVER_WAIT);
        loop {
            let now = self.clock.now();
            if stopped() || now >= end {
                return false;
            }
            self.clock.sleep(SERVER_POLL.min(end - now));
            let procs = self.sys.processes();
            if self.probe_of(&procs).steam {
                return false;
            }
            if self.server_state(&procs) == Server::No {
                return true;
            }
        }
    }

    /// Whether `p` is, right now, a service of the prefix without a server, old enough to be ended.
    fn still_orphan(&self, p: &ProcInfo, walk: &Cell<Duration>) -> bool {
        let procs = self.sys.processes();
        let Some(now) = procs
            .iter()
            .find(|q| q.pid == p.pid && q.start_time == p.start_time)
        else {
            return false;
        };
        let Some(dir) = self.sys.server_dir(&self.prefix()) else {
            return false;
        };
        is_service(now)
            && self.sys.now_secs().saturating_sub(now.start_time) >= ORPHAN_AGE_SECS
            && self.server_state(&procs) == Server::No
            && !tied_now(self.sys.as_ref(), &dir, std::slice::from_ref(now), walk)
                .0
                .is_empty()
    }

    /// Whether `p` still is a process of the prefix, right now: tied to it, or the `steam.exe` the
    /// app itself started.
    fn still_ours(&self, p: &ProcInfo, walk: &Cell<Duration>) -> bool {
        let procs = self.sys.processes_of(&[p.pid]);
        let Some(now) = procs.iter().find(|q| q.start_time == p.start_time) else {
            return false;
        };
        if self.child_seen(&procs) == ChildSeen::Running(p.pid) {
            return true;
        }
        self.sys.server_dir(&self.prefix()).is_some_and(|dir| {
            !tied_now(self.sys.as_ref(), &dir, std::slice::from_ref(now), walk)
                .0
                .is_empty()
        })
    }

    /// Closing Steam, after Wine's own stop: end every process that is proven the prefix's, within
    /// `limit`. Never its Wine server, which saves the registry.
    pub(super) fn end_what_is_left(&self, limit: Duration) {
        let end = self.clock.now() + limit;
        let walk = Cell::new(LOOK_WALK);
        let procs = self.sys.processes();
        let mut left = self.prefix_look(&procs, &walk).tied;
        if let ChildSeen::Running(pid) = self.child_seen(&procs) {
            if !left.iter().any(|p| p.pid == pid) {
                left.extend(procs.iter().find(|p| p.pid == pid).cloned());
            }
        }
        let mut notes = Vec::new();
        let ours = |p: &ProcInfo| self.still_ours(p, &walk);
        self.end_by_force(&left, &ours, end, limit, &mut notes);
        for line in notes {
            self.note(&line);
        }
    }

    /// End `procs`: SIGKILL once each (they ignore SIGTERM), each proven again by `still` right
    /// before it, then a wait for all of them together, at most `wait` and not past `end`.
    fn end_by_force(
        &self,
        procs: &[ProcInfo],
        still: &dyn Fn(&ProcInfo) -> bool,
        end: Duration,
        wait: Duration,
        notes: &mut Vec<String>,
    ) {
        let (mut waiting, mut ended, mut refused) = (Vec::new(), 0, 0);
        for p in procs {
            if self.clock.now() >= end || !still(p) {
                continue;
            }
            if self.sys.signal_if(p.pid, p.start_time, true) {
                waiting.push(p);
            } else if self.sys.alive(p.pid, p.start_time) {
                refused += 1;
            }
        }
        let end = end.min(self.clock.now() + wait);
        loop {
            let before = waiting.len();
            waiting.retain(|p| self.sys.alive(p.pid, p.start_time));
            ended += before - waiting.len();
            let now = self.clock.now();
            if waiting.is_empty() || now >= end {
                break;
            }
            self.clock.sleep(END_POLL.min(end - now));
        }
        if ended > 0 {
            notes.push(format!(
                "ended {ended} leftover processes of Steam's Windows"
            ));
        }
        let left = waiting.len() + refused;
        if left > 0 {
            notes.push(format!("{left} leftover processes could not be ended"));
        }
    }

    /// Write what the last cold start did to `steam.log`: after the log was started anew, so it
    /// stays with the start it belongs to.
    pub(super) fn write_cold_notes(&self) {
        let notes = std::mem::take(&mut *self.cold_notes.lock().unwrap_or_else(|e| e.into_inner()));
        for line in notes {
            self.note(&line);
        }
    }
}
