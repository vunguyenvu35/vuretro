//! When the session of a Windows game is over (tech design PC-HANDOFF-1, sections 2 and 4).

use super::wine_procs::ProcSys;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use vuretro_core::steam_play::Clock;

#[cfg(test)]
mod tests;

pub struct Handoff;

impl Handoff {
    pub fn new(_sys: Arc<dyn ProcSys>, _clock: Arc<dyn Clock>, _prefix: &Path) -> Handoff {
        Handoff
    }
    pub fn is_over(&mut self) -> bool {
        true
    }
    pub fn stop(&mut self) {}
    pub fn ran_for(&self) -> Option<Duration> {
        None
    }
    pub fn handed_off(&self) -> bool {
        false
    }
    pub fn ends_prefix(&self) -> bool {
        true
    }
    pub fn take_notes(&mut self) -> Vec<String> {
        Vec::new()
    }
}
