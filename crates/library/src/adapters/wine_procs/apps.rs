//! Which of the Mac's apps belong to a game's prefix (RAISE-WRONG-WINE-1): only those may be brought
//! to the front, centred or zoomed after a start. Proven by the tie of ADR-011, never by a name.

use super::matching::{Rule, Tie};
use super::prefix::tied_with;
use super::real::RealProcs;
use super::ProcSys;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The longest walk through mapped files in one call; what is left goes on at the next one.
const WALK: Duration = Duration::from_millis(100);

/// The apps of one prefix.
pub struct PrefixApps {
    sys: Box<dyn ProcSys>,
    prefix: PathBuf,
    tie: Tie,
}

impl PrefixApps {
    pub fn new(prefix: &Path) -> PrefixApps {
        PrefixApps::with(Box::new(RealProcs::new(Rule::Games)), prefix)
    }

    fn with(sys: Box<dyn ProcSys>, prefix: &Path) -> PrefixApps {
        PrefixApps {
            sys,
            prefix: prefix.to_path_buf(),
            tie: Tie::new(Rule::Games),
        }
    }

    /// Those of `pids` that are proven to be the prefix's now. One that is missing may only not be
    /// proven yet: ask again.
    pub fn of(&self, pids: &[u32]) -> Vec<u32> {
        let Some(server) = self.sys.server_dir(&self.prefix) else {
            return Vec::new();
        };
        let procs = self.sys.processes_of(pids);
        let (sys, walk) = (self.sys.as_ref(), Cell::new(WALK));
        let (tied, _) = tied_with(sys, &self.tie, &server, &procs, &walk, sys.now_secs());
        tied.into_iter().map(|p| p.pid).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ProcInfo, ServerDir, WalkEnd, WalkStep};
    use super::*;
    use std::sync::{Arc, Mutex};

    const GAME: &str = "/games/a";
    const STEAM: &str = "/steam";

    /// A Wine app: its files are all mapped, none is open, as on the real engines.
    #[derive(Clone, Copy)]
    struct AnApp {
        pid: u32,
        prefix: &'static str,
        /// How long the walk to its server's file takes, in ms.
        walk: u64,
    }

    #[derive(Clone)]
    struct Machine {
        apps: Vec<AnApp>,
        /// The time each call of `of` walked, in ms.
        walked: Arc<Mutex<u64>>,
    }

    fn server(prefix: &str) -> Option<ServerDir> {
        match prefix {
            GAME => Some(ServerDir::new(501, 1, 2)),
            STEAM => Some(ServerDir::new(501, 1, 3)),
            _ => None,
        }
    }

    impl ProcSys for Machine {
        fn processes(&self) -> Vec<ProcInfo> {
            self.apps
                .iter()
                .map(|a| ProcInfo {
                    pid: a.pid,
                    cmd: vec!["game.exe".into()],
                    start_time: 100,
                    wine: true,
                })
                .collect()
        }
        fn now_secs(&self) -> u64 {
            1000
        }
        fn server_dir(&self, prefix: &Path) -> Option<ServerDir> {
            server(prefix.to_str().unwrap())
        }
        fn descriptor_paths(&self, _pid: u32) -> Option<Vec<PathBuf>> {
            Some(Vec::new())
        }
        /// The cursor is the time walked so far.
        fn region_walk(
            &self,
            pid: u32,
            from: u64,
            _max_calls: u32,
            budget: Duration,
            hit: &dyn Fn(&Path) -> bool,
        ) -> WalkStep {
            let app = self.apps.iter().find(|a| a.pid == pid).unwrap();
            let left = app.walk - from;
            let spent = left.min(budget.as_millis() as u64);
            *self.walked.lock().unwrap() += spent;
            let dir = server(app.prefix).unwrap();
            let file = PathBuf::from("/private/tmp")
                .join(dir.uid_dir())
                .join(dir.server())
                .join("tmpmap-1");
            let end = match spent < left {
                true => WalkEnd::TimeBound,
                false if hit(&file) => WalkEnd::Hit,
                false => WalkEnd::Ended,
            };
            WalkStep {
                end,
                next: from + spent,
                calls: 1,
                spent: Duration::from_millis(spent),
            }
        }
    }

    fn machine(apps: &[(u32, &'static str, u64)]) -> Machine {
        Machine {
            apps: apps
                .iter()
                .map(|&(pid, prefix, walk)| AnApp { pid, prefix, walk })
                .collect(),
            walked: Default::default(),
        }
    }

    fn apps_of(m: &Machine, prefix: &str) -> PrefixApps {
        PrefixApps::with(Box::new(m.clone()), Path::new(prefix))
    }

    // R7 (REQ-FRONT-01, -02)
    #[test]
    fn only_the_apps_tied_to_the_prefix_are_given_back() {
        let m = machine(&[(10, STEAM, 5), (20, GAME, 5), (30, GAME, 5)]);
        assert_eq!(apps_of(&m, GAME).of(&[10, 20]), [20]);
        assert_eq!(apps_of(&m, STEAM).of(&[10, 20]), [10]);
        // 30 is the prefix's too, but was not asked about
        assert_eq!(apps_of(&m, GAME).of(&[10]), Vec::<u32>::new());
    }

    // R7 (REQ-FRONT-04): the walk that was cut goes on, also past Steam's own long one
    #[test]
    fn a_walk_that_was_cut_ends_at_a_later_call() {
        let m = machine(&[(10, STEAM, 150), (20, GAME, 130)]);
        let apps = apps_of(&m, GAME);
        let mut proven = Vec::new();
        for _ in 0..4 {
            *m.walked.lock().unwrap() = 0;
            proven.push(apps.of(&[10, 20]));
            assert!(*m.walked.lock().unwrap() <= 100, "at most 100 ms a call");
        }
        assert_eq!(proven, [vec![], vec![], vec![20], vec![20]]);
    }

    // R7 (REQ-FRONT-05)
    #[test]
    fn a_prefix_that_is_not_there_has_no_app() {
        let m = machine(&[(20, GAME, 5)]);
        assert_eq!(apps_of(&m, "/games/gone").of(&[20]), Vec::<u32>::new());
        // on the real machine too: this process is of no prefix
        let me = std::process::id();
        assert!(PrefixApps::new(Path::new("/games/gone"))
            .of(&[me])
            .is_empty());
        assert!(PrefixApps::new(&std::env::temp_dir()).of(&[me]).is_empty());
    }
}
