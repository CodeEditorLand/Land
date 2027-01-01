//! # Hosted::Execution::Capacity: per-lane permit bounds
//!
//! ## Contract
//!
//! - `Interactive` 64, `Normal` 128, `Background` 32: default permit counts for
//!   the three lanes.
//! - `Base(Lane)` returns the compiled default for a lane.
//! - `Fn(Lane)` returns the compiled default unless the lane's environment
//!   override names a positive `usize`:
//!   `LAND_REACTOR_LANES_INTERACTIVE_CAPACITY`,
//!   `LAND_REACTOR_LANES_NORMAL_CAPACITY`,
//!   `LAND_REACTOR_LANES_BACKGROUND_CAPACITY`.
//!
//! ## Limits
//!
//! - An unparsable, zero or negative override is ignored and the compiled
//!   default applies.
//! - Overrides are read when a `Handle` is created; the process-wide handle
//!   reads them once on first use.

/// Default permit count for the `Interactive` lane.
pub const Interactive: usize = 64;

/// Default permit count for the `Normal` lane.
pub const Normal: usize = 128;

/// Default permit count for the `Background` lane.
pub const Background: usize = 32;

/// Returns the compiled default permit count for `Lane`.
pub fn Base(Lane: Lane) -> usize {
	match Lane {
		Lane::Interactive => Interactive,

		Lane::Normal => Normal,

		Lane::Background => Background,
	}
}

/// Returns the configured permit count for `Lane`.
pub fn Fn(Lane: Lane) -> usize { super::Environment::Lane_Capacity(Lane) }

use super::Lane::ExecutionLane as Lane;
