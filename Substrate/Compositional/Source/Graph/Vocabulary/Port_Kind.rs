//! # Graph::Vocabulary::Port_Kind: Port_Kind

/// What a cell port carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VocabularyPort_Kind {
	Fact,

	Token,

	Env,

	Path,

	Attribute,

	Error,

	Telemetry,
}

pub mod All;

pub mod Name;

pub mod Parse;

use crate::Graph::Structure::Attribute::StructureAttribute as Attribute;
