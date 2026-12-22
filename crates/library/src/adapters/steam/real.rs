//! The real machine: processes (sysinfo), free space, the engine, Wine, the network.

use super::{Built, ProcInfo, SteamSys};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub struct RealSys;

impl RealSys {
    pub fn new() -> RealSys {
        RealSys
    }
}

impl SteamSys for RealSys {
    fn processes(&self) -> Vec<ProcInfo> {
        todo!()
    }
    fn free_space(&self, _path: &Path) -> Option<u64> {
        todo!()
    }
    fn engine_wine(&self) -> Option<PathBuf> {
        todo!()
    }
    fn fetch_engine(&self, _log: &dyn Fn(&str)) -> Result<PathBuf, String> {
        todo!()
    }
    fn machine(&self) -> (bool, bool) {
        todo!()
    }
    fn make_prefix(
        &self,
        _wine: &Path,
        _prefix: &Path,
        _env: &[(String, String)],
        _log: &dyn Fn(&str),
    ) -> Result<(), String> {
        todo!()
    }
    fn fetch(&self, _url: &str, _max: u64) -> Result<Vec<u8>, String> {
        todo!()
    }
    fn run(&self, _cmd: &Built, _limit: Duration, _log: &Path) -> Result<(), String> {
        todo!()
    }
    fn spawn(&self, _cmd: &Built, _log: &Path) -> Result<(), String> {
        todo!()
    }
}
