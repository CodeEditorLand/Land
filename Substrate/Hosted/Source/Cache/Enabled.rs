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
	crate::Environment::Typed::ReadLandReactorBuild()
}
