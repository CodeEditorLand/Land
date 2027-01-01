//! # Syntactic::Text::Patch: validated range edits on one source revision
//!
//! ## Contract
//!
//! - `Fn::Fn(Source: &str, Edits: &[Edit::PatchEdit]) -> Result<String,
//!   Refusal::PatchRefusal>`: applies an ordered, non-overlapping set of
//!   byte-span edits to `<Source>` and returns the new text, or refuses the
//!   whole set.
//! - `Edit::PatchEdit`: `Start`, `End`, `Expected` and `Replacement` for one
//!   span; `Edit::PatchEdit::New` derives `Expected` from the source.
//! - `MUST` verify `Expected` matches the bytes at each span before replacing
//!   them (mechanism: `Source[Start..End] == Expected`).
//! - `MUST NOT` re-read an edit's own replacement as source (mechanism: output
//!   built from the original source between spans).
//! - Refuses a span outside the source or reversed as `Range`, a span that
//!   splits a UTF-8 code point as `Boundary`, overlapping spans as `Overlap`,
//!   two insertions at one point or an insertion touching a replacement as
//!   `AmbiguousInsertion`, bytes that differ from `Expected` as `Drift`, and a
//!   realised length that overflows as `Capacity` (mechanism:
//!   `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not write to disk; the call is all-or-nothing and returns text only.
//! - Does not convert spans between OXC byte offsets and UTF-16 code units; the
//!   caller supplies byte spans.

/// One validated range edit.
pub mod Edit;

/// Why a set of edits could not be applied.
pub mod Refusal;

/// Apply the edits to one source text, or refuse all of them.
pub mod Fn;
