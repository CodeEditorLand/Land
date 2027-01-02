//! # TestSupport::Scratch::Unique_Dir: unique scratch directory path per call
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Label>) -> PathBuf`: creates a fresh scratch directory
//!   through `Scratch::Dir::Fn` with a process-local monotonic suffix appended
//!   to `<Label>` and returns its path without a drop guard.
//!
//! ## Limits
//!
//! - Suffix is process-local; the caller cleans the directory.

/// Create a fresh scratch directory with a unique per-call label suffix and return its path.
pub fn Fn(Prefix: &str, Label: &str) -> PathBuf {
	Dir::Fn(Prefix, &format!("{Label}-{}", Next::Fn()))
}

use super::{Dir, Next};

use std::path::PathBuf;
