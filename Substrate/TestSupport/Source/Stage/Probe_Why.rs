//! # TestSupport::Stage::Probe_Why: probe one stage identity and report cache status and reason
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Identity>, <Outputs_Current>) -> (Cache_Status, Why_Rebuilt)`
//!   probes the shared stage-cache manager for `<Identity>` using the caller's
//!   recorded-output checker and returns the decision's cache status and rebuild
//!   reason.
//!
//! ## Limits
//!
//! - Read-only; never records, restores or writes cache state.

/// Probe one stage identity through the shared manager and return its status
/// and rebuild reason.
pub fn Fn<F>(
	Root:&Path,

	Identity:&Identity,

	Outputs_Current:F,
) -> (Cache_Status, Why_Rebuilt)

where
	F: Fn(&[Output]) -> Output_State,

{

	let Decision = Hosted::Stage::Cache::Probe(
		&Manager_Of(Root),

		Identity,

		Outputs_Current,
	);

	(Decision.Cache(), Decision.Why())
}

use std::path::Path;

use Hosted::Stage::{
	Cache::{Identity, Manager_Of, Output, Output_State},
	Cache_Status,
	Why_Rebuilt,
};
