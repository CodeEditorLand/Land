//! # Carrier::Ontology::Migration::Inventory::SchemaColumn: one typed derived-schema column view
//!
//! ## Contract
//!
//! - `Struct` is the typed view of one declared column: `Name`, `Shape`
//!   (`Text`/`Flag`/`Unsigned`/`TextList`/`Text_Or_Flag`) and 0-based
//!   declaration `Position`.
//!
//! ## Limits
//!
//! - Derived view only; assembly lives in `Inventory::Query`.

/// One typed derived-schema column view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Column name.
	pub Name: String,

	/// Declared value shape label.
	pub Shape: String,

	/// 0-based declaration position.
	pub Position: u64,
}
