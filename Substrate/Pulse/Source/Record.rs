//! # Pulse::Record: the captured record and its watch pattern
//!
//! ## Contract
//!
//! - `Entry::Struct` is the canonical `Evidential::Record::Row` for one
//!   captured word and its fields.
//! - `Watch::RecordWatch` selects records by word and/or field substring.
//!
//! ## Limits
//!
//! - Pure value shapes; capture and storage live in `Capture`.

pub mod Entry;

pub mod Watch;
