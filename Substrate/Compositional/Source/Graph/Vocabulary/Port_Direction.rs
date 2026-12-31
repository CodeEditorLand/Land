//! # Graph::Vocabulary::Port_Direction: Port_Direction

/// The direction of a cell port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VocabularyPort_Direction {
	In,

	Out,

	InOut,
}

pub mod All;

pub mod Name;

pub mod Parse;
