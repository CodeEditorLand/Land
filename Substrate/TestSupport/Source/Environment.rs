//! # TestSupport::Environment: process environment guards for tests
//!
//! ## Contract
//!
//! - `Set::Fn(<Name>, <Value>) -> Guard`: sets `<Name>` to `<Value>` or removes
//!   it when `None`, restoring the previous value when the guard drops.
//! - `Cache::Fn(<Root>, <Enabled>) -> Cache_Guard`: sets `LAND_SHARED_CACHE` to
//!   `<Root>/Target/build-reactor` and `LAND_REACTOR_BUILD` to `1` when enabled
//!   or `0` when disabled, restoring both when the guard drops.
//!
//! ## Limits
//!
//! - Mutates the process environment: callers serialize environment-mutating
//!   tests with `TestSupport::Serial::Fn` and restore through Drop before the
//!   next test runs.
//! - Restores the exact prior value, including absence.

#[path = "Environment/Cache.rs"]
pub mod Cache;

#[path = "Environment/Set.rs"]
pub mod Set;

/// Restores one environment variable when dropped.
pub struct Guard {

	Name: &'static str,

	Saved: Option<OsString>,
}

/// Restores the shared-cache and reactor-build variables when dropped.
pub struct Cache_Guard {

	_Shared: Guard,

	_Reactor: Guard,
}

use std::ffi::OsString;
