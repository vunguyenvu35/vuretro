//! Archives in the Windows-game wizard (WIZ-ARCHIVE). Step 1 (ZIP-SPACE, ZIP-PROGRESS) holds
//! the pure size and text rules (`plan`) and the free-space reading (`staging`); step 3a holds
//! the safe, stoppable extraction (`extract`, used by `unpack`) and the staging folder.

pub mod decide;
pub mod emit;
pub mod extract;
#[cfg(test)]
pub(crate) mod fixtures;
pub mod job;
pub mod plan;
pub mod rank;
pub mod staging;
pub mod sweep;
