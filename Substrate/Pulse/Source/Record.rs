//! # Pulse::Record: the captured record and its watch pattern
//!
//! ## Contract
//!
//! - `Entry::Struct` records one captured word and its cleaned fields.
//! - `Watch::Struct` selects records by word and/or field substring.
//!
//! ## Limits
//!
//! - Pure value shapes; capture and storage live in `Capture`.

pub mod Entry;

pub mod Watch;
