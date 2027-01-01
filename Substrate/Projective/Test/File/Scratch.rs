//! # Projective::Test::File::Scratch: a per-test scratch directory
//!
//! ## Contract
//!
//! - `FileScratch` records a per-test scratch root under the system temp
//!   directory, removed on drop.
//!
//! ## Limits
//!
//! - Temp directory only; no store or repository files are touched.

#[path = "Scratch/Drop.rs"]
pub mod Drop;

#[path = "Scratch/New.rs"]
pub mod New;

#[path = "Scratch/Path.rs"]
pub mod Path;

pub(super) struct FileScratch {
	pub(super) Root: PathBuf,
}

use std::path::PathBuf;
