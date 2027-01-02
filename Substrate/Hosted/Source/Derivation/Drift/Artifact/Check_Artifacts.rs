//! # Hosted::Derivation::Drift::Artifact::Check_Artifacts: Machine::Check projection over compared artifacts

/// `Machine::Check` projection: one `Emitted` row per artifact with
/// `Changed: true` when the file is missing or stale.
pub fn Fn(Artifacts: &[Artifact]) -> Vec<Emitted> {
	Compare_Outputs(Artifacts)
		.into_iter()
		.map(|Each| {
			Emitted { Path: Each.Path, Changed: Each.State != State::Fresh }
		})
		.collect()
}

use crate::Derivation::{Artifact, Emitted};

use super::{Compare_Outputs::Fn as Compare_Outputs, State::Enum as State};
