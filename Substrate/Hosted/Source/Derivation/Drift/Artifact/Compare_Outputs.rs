//! # Hosted::Derivation::Drift::Artifact::Compare_Outputs: compare fresh rendered artifacts with the bytes on disk

/// Compare fresh rendered artifacts with the bytes on disk.
pub fn Fn(Artifacts: &[Artifact]) -> Vec<ArtifactState> {
	#[cfg(not(target_family = "wasm"))]
	{
		return crate::Execution::Rayon::Map(Artifacts, Compare_One);
	}

	#[cfg(target_family = "wasm")]
	{
		Artifacts.iter().map(Compare_One).collect()
	}
}

use crate::Derivation::Artifact;

use super::{
	ArtifactState::Struct as ArtifactState,
	Compare_One::Fn as Compare_One,
};
