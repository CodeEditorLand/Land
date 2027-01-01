//! # Syntactic::Text: source text primitives
//!
//! ## Contract
//!
//! - `Patch::Fn::Fn(<Source>, <Edits>) -> Result<String,
//!   Refusal::PatchRefusal>` MUST apply an ordered, non-overlapping set of
//!   byte-span edits, verifying each `Expected` slice before replacing it, or
//!   refuse the whole set.
//! - `Patch::Edit::PatchEdit::New` MUST derive `Expected` from the source and
//!   refuse a reversed, out-of-range or split-code-point span.
//!
//! ## Limits
//!
//! - Pure text; no parser, file I/O or span conversion. OXC spans are UTF-8
//!   byte offsets and can be passed directly.
//!
//! Because: every source rewrite needs the same drift-proof, all-or-nothing
//! edit step whether it rewrites TypeScript, CSS or HTML.

pub mod Patch;
