//! # Syntactic::Text::Patch::Edit: one validated range edit

/// One validated range edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchEdit {
	/// The first byte of the span.
	pub Start: usize,

	/// The byte after the span.
	pub End: usize,

	/// The bytes the span must hold before the edit applies.
	pub Expected: String,

	/// The bytes that replace the span.
	pub Replacement: String,
}

impl PatchEdit {
	/// Build one edit from a source slice.
	///
	/// # Errors
	///
	/// Returns `Refusal::Range` for a reversed or out-of-range span and
	/// `Refusal::Boundary` when a span splits a UTF-8 code point.
	pub fn New(
		Source: &str,

		Start: usize,

		End: usize,

		Replacement: impl Into<String>,
	) -> Result<Self, Refusal> {
		if Start > End || End > Source.len() {
			return Err(Refusal::Range);
		}

		if !Source.is_char_boundary(Start) || !Source.is_char_boundary(End) {
			return Err(Refusal::Boundary);
		}

		Ok(Self {
			Start,
			End,
			Expected: Source[Start..End].to_string(),
			Replacement: Replacement.into(),
		})
	}
}

use super::Refusal::PatchRefusal as Refusal;
