//! # TestSupport::Scratch::Unique: unique scratch directory guard per call
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Label>) -> Guard`: creates a fresh scratch directory through
//!   `Scratch::Temp::Fn` with a process-local monotonic suffix appended to
//!   `<Label>`, removed when the guard drops.
//!
//! ## Limits
//!
//! - Suffix is process-local; the directory is keyed by
//!   prefix/label/suffix/pid.

/// Create a fresh scratch directory removed on drop with a unique per-call label suffix.
pub fn Fn(Prefix: &str, Label: &str) -> Temp::Guard {
	Temp::Fn(Prefix, &format!("{Label}-{}", Next::Fn()))
}

use super::{Next, Temp};
