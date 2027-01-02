//! # Carrier::Ontology::Migration::Inventory::IpcRoute: typed IPC route-policy tuple row view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over one `IpcRoute` fact family row of an
//!   authored typed table `pub const Const` tuple row: table `Table` (`Alias`,
//!   `Tier`, `Swallow`, `StockChannel`, `Pinned`, `Predicate`,
//!   `DisabledWire`), `Key`, `Value`, `Extra` (empty for shorter tuples), plus
//!   source `Path`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed IPC route-policy tuple row view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Table name (source file stem).
	pub Table: String,

	/// First tuple field.
	pub Key: String,

	/// Second tuple field (empty when the row is a single value).
	pub Value: String,

	/// Third tuple field (empty when the row has fewer than three fields).
	pub Extra: String,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the source span.
	pub Digest: String,
}
