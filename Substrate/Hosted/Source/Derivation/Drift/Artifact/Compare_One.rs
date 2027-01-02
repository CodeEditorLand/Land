//! # Hosted::Derivation::Drift::Artifact::Compare_One: compare one fresh rendered artifact with the bytes on disk

/// Compare one fresh rendered artifact with the bytes on disk.
pub(super) fn Fn(Each: &Artifact) -> ArtifactState {
	let Fresh_Digest = crate::Digest::Bytes::Fn(Each.Text.as_bytes());

	match crate::Digest::Stream::Read(&Each.Path) {
		Ok((Committed_Digest, Committed_Bytes)) => {
			let State =
				match crate::File::Writes::Same::Fn(&Each.Path, Each.Text.as_bytes()) {
					true => State::Fresh,

					false => {
						State::Stale {
							Committed: Committed_Bytes,

							Fresh: Each.Text.len() as u64,
						}
					},
				};

			ArtifactState {
				Path: Each.Path.clone(),
				State,
				Committed_Digest,
				Fresh_Digest,
			}
		},

		Err(Why) => {
			ArtifactState {
				Path: Each.Path.clone(),

				State: State::Missing { Reason: Why.to_string() },

				Committed_Digest: String::new(),

				Fresh_Digest,
			}
		},
	}
}

use crate::Derivation::Artifact;

use super::{ArtifactState::Struct as ArtifactState, State::Enum as State};
