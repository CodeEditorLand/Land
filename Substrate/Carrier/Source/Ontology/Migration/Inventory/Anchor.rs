//! # Carrier::Ontology::Migration::Inventory::Anchor: one derived file#symbol anchor
//!
//! ## Contract
//!
//! - `Struct` records one derived anchor: source `Path`, `Symbol` (declared
//!   name or test title), closed `Family` (`Declaration`/`Item`/`Test`),
//!   owning derived `TypeID` or test identity, 1-based `Line` and content
//!   `Digest`.
//! - `Key` renders the canonical `<Path>#<Symbol>` anchor text; anchors are
//!   derived from the snapshot rows by the Snapshot query owner and are not
//!   persisted as separate rows.
//!
//! ## Limits
//!
//! - Pure value only; derivation and resolution live in `Inventory::Query`.

/// One derived file#symbol anchor.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Owning source file path.
	pub Path: String,

	/// Declared symbol name or test title.
	pub Symbol: String,

	/// Closed anchor family.
	pub Family: AnchorKind::Enum,

	/// Owning derived TypeID, or `Path#Module::Name` style identity for tests.
	pub TypeID: String,

	/// 1-based declaration line.
	pub Line: u64,

	/// SHA-256 of the anchored source span (64 lowercase hex).
	pub Digest: String,
}

impl Struct {
	/// Canonical `<Path>#<Symbol>` anchor text.
	pub fn Key(&self) -> String {
		format!("{}#{}", self.Path, self.Symbol)
	}
}

use crate::Ontology::Migration::Inventory::AnchorKind;
