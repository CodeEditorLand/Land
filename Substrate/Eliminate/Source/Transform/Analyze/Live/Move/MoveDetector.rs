//! # Eliminate::Transform::Analyze::Live::Move::MoveDetector: the visitor that notices a by-value use

/// The visitor that notices a by-value use of one identifier.
pub(in crate::Transform::Analyze::Live) struct MoveMoveDetector<'a> {
	/// The identifier name being watched.
	pub(in crate::Transform::Analyze::Live) Target: &'a str,

	/// True once a by-value use has been seen.
	pub(in crate::Transform::Analyze::Live) Found: bool,

	/// Whether arithmetic operands are treated as reads rather than moves.
	pub(in crate::Transform::Analyze::Live) SkipOperators: bool,
}

mod Borrowed;

mod Visit;
