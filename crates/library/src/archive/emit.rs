//! The event emitter of REQ-WIZA-24 (TA ruling R4): it keeps only the latest report and sends it
//! at most four times a second. The first report, the last one (`bytes_done == bytes_total`) and
//! the end of each phase are always sent; a timer tick sends what is pending, so a stretch with
//! no news is never longer than the tick. The values are cumulative, so a dropped report loses
//! nothing. The clock is a trait so that the rate is tested with a fake one.

use std::sync::Mutex;
use vuretro_core::pcprofile::ArchiveProgress;

/// Milliseconds since some fixed moment.
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// The clock of the machine.
pub struct SystemClock(std::time::Instant);

impl SystemClock {
    pub fn new() -> Self {
        SystemClock(std::time::Instant::now())
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        self.0.elapsed().as_millis() as u64
    }
}

/// The least time between two sends (four a second).
pub const MIN_GAP_MS: u64 = 250;

pub struct ProgressEmitter<C: Clock, F: Fn(&ArchiveProgress) + Send + Sync> {
    clock: C,
    send: F,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    last_sent_at: Option<u64>,
    pending: Option<ArchiveProgress>,
}

impl<C: Clock, F: Fn(&ArchiveProgress) + Send + Sync> ProgressEmitter<C, F> {
    pub fn new(clock: C, send: F) -> Self {
        ProgressEmitter {
            clock,
            send,
            state: Mutex::new(State::default()),
        }
    }

    /// A report from the unpack: sent now or kept as the latest.
    pub fn report(&self, _p: &ArchiveProgress) {
        todo!("4a")
    }

    /// The timer: send what is pending when the gap has passed.
    pub fn tick(&self) {
        todo!("4a")
    }

    /// The end of a phase: send what is pending now, whatever the gap.
    pub fn flush(&self) {
        todo!("4a")
    }
}
