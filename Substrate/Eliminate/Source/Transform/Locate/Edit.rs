//! # Eliminate::Transform::Locate::Edit: validated byte-range edits
//!
//! ## Contract
//!
//! - `LocateEdit`: one edit: the byte span `Start..End`, the `Expected` bytes
//!   the span must hold, and the `Replacement` bytes.
//! - `Fn::Fn(Source:&str, Edits:&[Struct]) -> Option<String>`: apply the edits,
//!   sorted by `Start`, in one pass, or return `None` for the whole set.
//! - `MUST NOT` re-read a replacement as source; the result is built from the
//!   source slices between edits (mechanism: `Cursor` into `Source`).
//! - Refuses a reversed or out-of-range span, a span that splits a UTF-8 code
//!   point, an overlapping range and bytes that differ from `Expected`
//!   (mechanism: `Option`, `match`).
//!
//! ## Limits
//!
//! - Does not report which edit was refused; the answer is one `None`.
//! - Does not merge edits that start at the same offset; the second one is
//!   refused as overlapping.
//! - Does not validate the result as Rust; callers re-parse it.

/// One validated range edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocateEdit {
	/// The first byte of the span.
	pub Start: usize,

	/// The byte after the span.
	pub End: usize,

	/// The bytes the span must hold before the edit applies.
	pub Expected: String,

	/// The bytes that replace the span.
	pub Replacement: String,
}

pub mod Fn;
