//! What a program of a game's prefix means for the session (tech design PC-HANDOFF-1, section 2):
//! whether it keeps the session open. By its name only; that it is the prefix's is proven by the tie.

use super::ProcInfo;

/// What a process tied to the game's prefix is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Keeps the session open until it ends.
    Program,
    /// Keeps it open until another program has been seen; after that it is passing.
    Updater,
    /// Waited for a short time only.
    Passing,
    /// Never keeps it open.
    Service,
}

/// What `p` is. `young`: it was first seen at most 5 s ago, on the session's own clock.
pub fn class_of(_p: &ProcInfo, _young: bool) -> Class {
    Class::Service
}
