//! # TestSupport::Environment::Cache: isolate the shared stage-cache environment
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Enabled>) -> Cache_Guard`: sets `LAND_SHARED_CACHE` to
//!   `<Root>/Target/build-reactor` and `LAND_REACTOR_BUILD` to `1` when enabled
//!   or `0` when disabled, restoring both when the guard drops.
//!
//! ## Limits
//!
//! - Mutates the process environment; callers serialize with
//!   `TestSupport::Serial::Fn`.

/// Isolate the shared stage-cache environment for one scratch root.
pub fn Fn(Root: &Path, Enabled: bool) -> Cache_Guard {
	let Shared =
		Root.join("Target/build-reactor").to_string_lossy().into_owned();

	Cache_Guard {
		_Shared: Set::Fn("LAND_SHARED_CACHE", Some(&Shared)),

		_Reactor: Set::Fn(
			"LAND_REACTOR_BUILD",
			Some(match Enabled {
				true => "1",

				false => "0",
			}),
		),
	}
}

use std::path::Path;

use super::{Cache_Guard, Set};
