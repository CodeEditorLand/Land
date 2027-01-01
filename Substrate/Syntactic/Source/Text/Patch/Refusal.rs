//! # Syntactic::Text::Patch::Refusal: why a set of edits could not be applied

/// Why a set of edits could not be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchRefusal {

	/// A span is reversed or outside the source.
	Range,

	/// A span does not fall on a UTF-8 code point boundary.
	Boundary,

	/// Two spans overlap.
	Overlap,

	/// Two insertions meet, or an insertion touches a replacement.
	AmbiguousInsertion,

	/// The bytes at a span are not the ones the edit was computed from.
	Drift,

	/// The realised length does not fit the platform's address space.
	Capacity,
}
