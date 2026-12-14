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

    /// A report from the unpack: sent now (the first, the last, or when the gap has passed) or
    /// kept as the latest.
    pub fn report(&self, p: &ArchiveProgress) {
        let now = self.clock.now_ms();
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let last = matches!(p.bytes_total, Some(total) if p.bytes_done == total);
        let due = st
            .last_sent_at
            .is_none_or(|t| now.saturating_sub(t) >= MIN_GAP_MS);
        if due || last {
            st.last_sent_at = Some(now);
            st.pending = None;
            (self.send)(p);
        } else {
            st.pending = Some(p.clone());
        }
    }

    /// The timer: send what is pending when the gap has passed.
    pub fn tick(&self) {
        let now = self.clock.now_ms();
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let due = st
            .last_sent_at
            .is_none_or(|t| now.saturating_sub(t) >= MIN_GAP_MS);
        if due {
            if let Some(p) = st.pending.take() {
                st.last_sent_at = Some(now);
                (self.send)(&p);
            }
        }
    }

    /// The end of a phase: send what is pending now, whatever the gap.
    pub fn flush(&self) {
        let now = self.clock.now_ms();
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(p) = st.pending.take() {
            st.last_sent_at = Some(now);
            (self.send)(&p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    #[derive(Clone)]
    struct Fake(Arc<AtomicU64>);

    impl Fake {
        fn set(&self, ms: u64) {
            self.0.store(ms, Ordering::Relaxed);
        }
    }

    impl Clock for Fake {
        fn now_ms(&self) -> u64 {
            self.0.load(Ordering::Relaxed)
        }
    }

    fn p(done: u64, total: Option<u64>) -> ArchiveProgress {
        ArchiveProgress {
            job: None,
            phase: "unpacking".into(),
            files_done: done / 10,
            files_total: 100,
            bytes_done: done,
            bytes_total: total,
        }
    }

    type Sent = Arc<Mutex<Vec<(u64, ArchiveProgress)>>>;

    fn emitter() -> (
        Fake,
        Sent,
        ProgressEmitter<Fake, impl Fn(&ArchiveProgress) + Send + Sync>,
    ) {
        let clock = Fake(Arc::new(AtomicU64::new(0)));
        let sent: Sent = Arc::new(Mutex::new(Vec::new()));
        let (c, s) = (clock.clone(), sent.clone());
        let e = ProgressEmitter::new(clock.clone(), move |p: &ArchiveProgress| {
            s.lock().unwrap().push((c.now_ms(), p.clone()));
        });
        (clock, sent, e)
    }

    #[test]
    fn the_first_report_is_always_sent_at_once() {
        let (_, sent, e) = emitter();
        e.report(&p(10, Some(1000)));
        assert_eq!(sent.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_burst_is_sent_at_most_four_times_a_second() {
        let (clock, sent, e) = emitter();
        // a report every 10 ms for 3 seconds, as a fast disk would give
        for i in 0..300u64 {
            clock.set(i * 10);
            e.report(&p(i, Some(10_000)));
        }
        let sent = sent.lock().unwrap();
        for second in 0..3u64 {
            let n = sent
                .iter()
                .filter(|(at, _)| *at >= second * 1000 && *at < (second + 1) * 1000)
                .count();
            assert!(n <= 4, "{n} sent in second {second}");
            assert!(n >= 3, "{n} sent in second {second}: too few");
        }
        // the first one went at once
        assert_eq!(sent[0].0, 0);
    }

    #[test]
    fn the_report_that_says_done_is_sent_at_once_even_inside_the_gap() {
        let (clock, sent, e) = emitter();
        e.report(&p(10, Some(1000)));
        clock.set(5);
        e.report(&p(1000, Some(1000)));
        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[1].1.bytes_done, 1000);
    }

    #[test]
    fn what_is_sent_is_the_latest_and_never_goes_back() {
        let (clock, sent, e) = emitter();
        for i in 0..100u64 {
            clock.set(i * 20);
            e.report(&p(i * 7, Some(100_000)));
        }
        e.flush();
        let sent = sent.lock().unwrap();
        let bytes: Vec<u64> = sent.iter().map(|(_, p)| p.bytes_done).collect();
        assert!(bytes.windows(2).all(|w| w[0] < w[1]), "{bytes:?}");
        // the last thing the unpack said is the last thing sent
        assert_eq!(*bytes.last().unwrap(), 99 * 7);
    }

    #[test]
    fn the_end_of_a_phase_sends_what_is_pending_once() {
        let (clock, sent, e) = emitter();
        e.report(&p(10, Some(1000)));
        clock.set(100);
        e.report(&p(500, Some(1000)));
        assert_eq!(sent.lock().unwrap().len(), 1, "held back by the gap");
        e.flush();
        assert_eq!(sent.lock().unwrap().len(), 2);
        assert_eq!(sent.lock().unwrap()[1].1.bytes_done, 500);
        e.flush();
        assert_eq!(
            sent.lock().unwrap().len(),
            2,
            "nothing pending: nothing sent"
        );
    }

    #[test]
    fn the_timer_sends_the_pending_report_once_the_gap_has_passed() {
        let (clock, sent, e) = emitter();
        e.report(&p(10, Some(1000)));
        clock.set(100);
        e.report(&p(500, Some(1000)));
        clock.set(200);
        e.tick();
        assert_eq!(sent.lock().unwrap().len(), 1, "the gap has not passed");
        clock.set(300);
        e.tick();
        assert_eq!(sent.lock().unwrap().len(), 2);
        e.tick();
        assert_eq!(sent.lock().unwrap().len(), 2, "nothing new, nothing sent");
    }

    #[test]
    fn no_stretch_of_news_is_held_back_for_two_seconds_when_a_timer_runs() {
        let (clock, sent, e) = emitter();
        // reports stop at 120 ms (a slow entry), the timer keeps going every 250 ms
        e.report(&p(10, Some(1000)));
        clock.set(120);
        e.report(&p(900, Some(1000)));
        for t in (250..=2500).step_by(250) {
            clock.set(t);
            e.tick();
        }
        let sent = sent.lock().unwrap();
        let last_news = sent.last().unwrap();
        assert_eq!(last_news.1.bytes_done, 900);
        assert!(
            last_news.0 < 2000,
            "news held back until {} ms",
            last_news.0
        );
    }
}
