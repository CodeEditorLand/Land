//! # Hosted::Cache::Enabled: reactor build-cache gate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true unless `LAND_REACTOR_BUILD` trims and folds to `0`,
//!   `false`, `off`, `no` or `disabled`.
//!
//! ## Limits
//!
//! - Reads the environment on every call.

/// Whether the reactor build cache is enabled for this process.
pub fn Fn() -> bool {
	!std::env::var("LAND_REACTOR_BUILD").ok().is_some_and(|Value| {
		matches!(
			Value.trim().to_ascii_lowercase().as_str(),
			"0" | "false" | "off" | "no" | "disabled"
		)
	})
}
