//! # Carrier::Ontology::Migration::Inventory::Tier: typed tier-capability fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `Tier` fact family rows of one
//!   `FeatureCore::Registry::Capability` row: capability `Name`, `Domain`,
//!   declared `Default`, allowed `Values`, `Description`, source `Path`,
//!   `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed tier-capability view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Capability name (for example `IPC`).
	pub Name: String,

	/// Capability domain label.
	pub Domain: String,

	/// Declared default value.
	pub Default: String,

	/// Allowed tier values.
	pub Values: Vec<String>,

	/// One-line capability description.
	pub Description: String,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the source span.
	pub Digest: String,
}
