//! # Carrier::Ontology::Migration::Inventory::DocAnchor: typed documentation heading anchor view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `DocAnchor` fact family rows of one
//!   module/item doc heading (`//!`/`///` line starting with `#`): owning file
//!   `Path`, heading `Text`, 1-based `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed documentation heading anchor view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Owning source file path.
	pub Path: String,

	/// Heading text without the leading hash marks.
	pub Text: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the heading line.
	pub Digest: String,
}
