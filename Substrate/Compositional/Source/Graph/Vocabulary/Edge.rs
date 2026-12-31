//! # Graph::Vocabulary::Edge: Edge

/// One typed edge between two nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VocabularyEdge {
	Requires,

	Provides,

	Binds,

	Activates,

	Guards,

	Protects,

	Uses,

	Subscribes,

	Emits,

	Derives,

	Evidences,

	Owns,

	Borrows,

	Selects,

	Includes,

	Excludes,

	Reconciles,
}

pub mod All;

pub mod Name;

pub mod Parse;
