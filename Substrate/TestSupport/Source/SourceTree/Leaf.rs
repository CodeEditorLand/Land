//! # TestSupport::SourceTree::Leaf: one source leaf with its root-relative path and text
//!
//! ## Contract
//!
//! - `Leaf`: one collected `.rs` source leaf with its Land-root-relative slash
//!   `Path` and UTF-8 `Text`.
//!
//! ## Limits
//!
//! - Data only; a future derived `SourceInventory` can supply the same rows
//!   with hashes.

/// One collected source leaf with its Land-root-relative slash path and UTF-8 text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
	/// Land-root-relative path using forward slashes.
	pub Path: String,

	/// UTF-8 source text.
	pub Text: String,
}
