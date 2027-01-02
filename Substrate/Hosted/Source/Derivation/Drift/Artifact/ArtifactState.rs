//! # Hosted::Derivation::Drift::Artifact::ArtifactState: one artifact compared against the bytes on disk

/// One artifact compared against the bytes on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Path: PathBuf,

	pub State: State,

	/// `Hosted::Digest::Bytes` of the committed bytes; empty when missing.
	pub Committed_Digest: String,

	/// `Hosted::Digest::Bytes` of the fresh rendered text.
	pub Fresh_Digest: String,
}

use std::path::PathBuf;

use super::State::Enum as State;
