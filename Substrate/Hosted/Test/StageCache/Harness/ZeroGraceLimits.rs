//! # Hosted::Test::StageCache::Harness::ZeroGraceLimits: zero-capacity,
//! zero-grace cache limits
//!
//! ## Contract
//!
//! - `Fn() -> Hosted::Cache::Limits::Limits`: limits with `Max_Entries = 0`, no age or
//!   byte cap and `Temp_Grace = Duration::ZERO`.

/// Limits with zero capacity, no age or byte cap and zero temp grace.
pub fn Fn() -> Hosted::Cache::Limits::Limits {
	let mut Limits = Hosted::Cache::Limits::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	Limits.Temp_Grace = Duration::ZERO;

	Limits
}

use std::time::Duration;
