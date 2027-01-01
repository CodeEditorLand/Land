//! # TestSupport::Scratch::Temp: scratch directory guard removed on drop
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Name>) -> Guard`: creates a fresh scratch directory through
//!   `Scratch::Dir::Fn` and removes it when the guard drops; `Root` holds the
//!   path.
//!
//! ## Limits
//!
//! - Keyed by prefix/name/process id like `Scratch::Dir::Fn`; callers needing
//!   per-test uniqueness pass a unique name.

/// A scratch directory removed when the value drops.
pub struct Guard {
	pub Root: PathBuf,
}

/// Create a fresh scratch directory removed when the returned guard drops.
pub fn Fn(Prefix: &str, Name: &str) -> Guard {
	Guard { Root: super::Dir::Fn(Prefix, Name) }
}

impl Drop for Guard {
	fn drop(&mut self) { super::Clean::Fn(&self.Root); }
}

use std::path::PathBuf;
