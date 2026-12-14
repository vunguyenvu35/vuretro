//! Archives in the Windows-game wizard (WIZ-ARCHIVE). Step 1 (ZIP-SPACE, ZIP-PROGRESS) holds
//! the pure size and text rules (`plan`) and the free-space reading (`staging`).

pub mod decide;
pub mod plan;
pub mod staging;
