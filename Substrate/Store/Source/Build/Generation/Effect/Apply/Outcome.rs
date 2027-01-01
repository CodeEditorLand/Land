//! # LibraryStore::Build::Generation::Effect::Apply::Outcome: what one effect application did

/// What one effect application did, or would do in a dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyOutcomeRow {
	/// The canonical effect name (`Write`, `Delete`, `Record`, `Watch`).
	pub Effect: String,

	/// The path the effect touches, when it touches one.
	pub Path: Option<String>,

	/// Whether the file changed (`Write`) or existed (`Delete`).
	pub Changed: bool,

	/// The receipt identity (`Record`), or `None`.
	pub Receipt: Option<String>,

	/// The producer the effect names, when it names one.
	pub Producer: Option<String>,
}

use super::*;
