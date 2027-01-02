//! # Carrier::Ontology::Migration::Inventory::RoutePreset: typed route preset/alias fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `RoutePreset` fact family rows of one
//!   named route row (`Named_Rows`: `Name`, `Policy`, `Base`) or extra preset
//!   (`Extra_Presets`: `Name`, `Shell`, `Workbench`, `ExtensionHost`,
//!   `Transport`), plus source `Path`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed route preset/alias view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Preset or alias name.
	pub Name: String,

	/// Closed policy label (named rows).
	pub Policy: String,

	/// Canonical base route id (aliases; empty when not an alias).
	pub Base: String,

	/// Shell dimension (extra presets).
	pub Shell: String,

	/// Workbench dimension (extra presets).
	pub Workbench: String,

	/// Extension-host dimension (extra presets).
	pub ExtensionHost: String,

	/// Transport dimension (extra presets).
	pub Transport: String,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the source span.
	pub Digest: String,
}
