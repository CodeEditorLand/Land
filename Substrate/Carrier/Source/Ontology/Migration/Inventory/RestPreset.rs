//! # Carrier::Ontology::Migration::Inventory::RestPreset: typed Rest slot-preset macro fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `RestPreset` fact family rows of one
//!   `Define_Rest_Preset!` invocation: preset `Name`, `Capability`, `Tier`,
//!   `Generator`, optional `Guard`, source `Path`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed Rest slot-preset macro view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Preset type name.
	pub Name: String,

	/// Compile-time capability label.
	pub Capability: String,

	/// Compile-time tier label.
	pub Tier: String,

	/// Compile-time generator label.
	pub Generator: String,

	/// Optional compile-time guard label.
	pub Guard: Option<String>,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the source span.
	pub Digest: String,
}
