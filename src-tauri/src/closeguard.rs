//! The close guard (REQ-WIZA-44): closing the window or quitting while an archive is being
//! unpacked asks once. The decision is pure and tested here; `main.rs` shows the question.
//! The strings are the Designer's (screen spec, S14); `strings_equal_the_screen_spec` pins them.

use std::sync::atomic::{AtomicBool, Ordering};

pub const TITLE: &str = "Quit while unpacking?";
pub const MESSAGE: &str = "An archive is still being unpacked. Quit and discard the partial files?";
pub const KEEP_LABEL: &str = "Keep working";
pub const QUIT_LABEL: &str = "Quit";

/// What to do with a request to close or quit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Let it close.
    Allow,
    /// Stop it and ask the person.
    Ask,
    /// Stop it; the question is already on the screen (no second one).
    Hold,
}

#[derive(Default)]
pub struct CloseGuard {
    confirmed: AtomicBool,
    asking: AtomicBool,
}

impl CloseGuard {
    pub fn new() -> CloseGuard {
        CloseGuard::default()
    }

    /// A window close or a quit was requested; `running` says whether an unpack runs now.
    pub fn request(&self, running: bool) -> Verdict {
        if !running || self.confirmed.load(Ordering::SeqCst) {
            return Verdict::Allow;
        }
        if self.asking.swap(true, Ordering::SeqCst) {
            Verdict::Hold
        } else {
            Verdict::Ask
        }
    }

    /// The person chose "Quit": later requests are allowed (the partial files go at the next
    /// start).
    pub fn quit_chosen(&self) {
        self.confirmed.store(true, Ordering::SeqCst);
    }

    /// The person chose "Keep working".
    pub fn keep_chosen(&self) {
        self.asking.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_running_closes_without_a_question() {
        let g = CloseGuard::new();
        assert_eq!(g.request(false), Verdict::Allow);
        assert_eq!(g.request(false), Verdict::Allow);
    }

    #[test]
    fn a_running_unpack_asks_once_and_a_second_request_waits_for_the_answer() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        assert_eq!(g.request(true), Verdict::Hold);
        assert_eq!(g.request(true), Verdict::Hold);
    }

    #[test]
    fn keep_working_does_nothing_and_the_next_close_asks_again() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        g.keep_chosen();
        assert_eq!(g.request(true), Verdict::Ask);
    }

    #[test]
    fn quit_lets_the_close_through() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        g.quit_chosen();
        assert_eq!(g.request(true), Verdict::Allow);
        assert_eq!(g.request(false), Verdict::Allow);
    }

    #[test]
    fn when_the_unpack_ends_while_the_question_is_open_the_next_request_closes() {
        let g = CloseGuard::new();
        assert_eq!(g.request(true), Verdict::Ask);
        g.keep_chosen();
        assert_eq!(g.request(false), Verdict::Allow);
    }

    #[test]
    fn strings_equal_the_screen_spec() {
        let spec = include_str!("../../docs/03-design/WIZ-ARCHIVE/screen-spec.md");
        let line = spec
            .lines()
            .find(|l| l.contains("S14 close during unpack"))
            .expect("the spec has the S14 line");
        for (what, text) in [
            ("title", TITLE),
            ("message", MESSAGE),
            ("cancel label", KEEP_LABEL),
            ("confirm label", QUIT_LABEL),
        ] {
            assert!(
                line.contains(&format!("{what} \"{text}\"")),
                "{what}: {text:?} is not in {line}"
            );
        }
    }
}
