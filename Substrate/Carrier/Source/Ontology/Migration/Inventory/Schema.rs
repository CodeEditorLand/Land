//! # Carrier::Ontology::Migration::Inventory::Schema: typed derived-kind schema declaration view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `Schema` fact family rows of one
//!   `Define_Derived_Kind_Table!` declaration row: `Variant`, stable `Name`,
//!   redb `Table`, owning `Producer`, schema `Version`, codec `Tag`, canonical
//!   `Slots`, ordered `Columns` and source `Path`/`Line`/`Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed derived-kind schema declaration view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Declaration variant identifier.
	pub Variant: String,

	/// Stable kind name.
	pub Name: String,

	/// Redb table name.
	pub Table: String,

	/// Owning producer id.
	pub Producer: String,

	/// Declared schema version.
	pub Version: u64,

	/// Declared codec tag.
	pub Tag: u64,

	/// Canonical Container slot set name.
	pub Slots: String,

	/// Declared columns in declaration order.
	pub Columns: Vec<super::SchemaColumn::Struct>,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the schema declaration source span.
	pub Digest: String,
}
