//! # Projective::Test::File::Scratch: a per-test scratch directory
//!
//! ## Contract
//!
//! - `Struct` records a per-test scratch root under the system temp directory,
//!   removed on drop.
//!
//! ## Limits
//!
//! - Temp directory only; no store or repository files are touched.

use std::path::PathBuf;

pub mod Drop;

pub mod New;

pub mod Path;

pub(super) struct Struct {
	pub(super) Root:PathBuf,
}
