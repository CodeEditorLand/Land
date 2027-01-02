//! # Carrier::Ontology::Migration::Inventory::Feature: typed FeatureCore feature fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `Feature` fact family rows of one
//!   `FeatureCore::Registry::Feature` row: feature `Name`, `Owner` crate,
//!   `Domain`, `Strategy`, `Policy`, `Description`, `Requires`, `Hooks`,
//!   `Workbenches`, source `Path`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed FeatureCore feature view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Feature name.
	pub Name: String,

	/// Owning crate / element.
	pub Owner: String,

	/// Feature domain label.
	pub Domain: String,

	/// Implementation strategy label.
	pub Strategy: String,

	/// Selection policy label.
	pub Policy: String,

	/// One-line description.
	pub Description: String,

	/// Required feature names.
	pub Requires: Vec<String>,

	/// Hook names.
	pub Hooks: Vec<String>,

	/// Workbench dimension labels.
	pub Workbenches: Vec<String>,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the source span.
	pub Digest: String,
}
