//! # Hosted::Test::StageCache::Harness::Temporary: fresh scratch directory for
//! one stage-cache test
//!
//! ## Contract
//!
//! - `Fn(Name) -> PathBuf`: a fresh `land-stage-cache` scratch directory
//!   created through `TestSupport::Scratch::Dir::Fn`, keyed by `Name` and a
//!   process-local counter.

/// A fresh `land-stage-cache` scratch directory keyed by `Name` and a
/// process-local counter.
pub fn Fn(Name: &str) -> PathBuf {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-stage-cache",
		&format!("{Name}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	)
}

use std::{
	path::PathBuf,
	sync::atomic::{AtomicUsize, Ordering},
};
