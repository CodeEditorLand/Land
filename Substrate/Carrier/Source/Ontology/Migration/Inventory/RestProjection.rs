//! # Carrier::Ontology::Migration::Inventory::RestProjection: typed Rest projection macro fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `RestProjection` fact family rows of
//!   one `Define_Rest_Projection!` / `Define_Rest_Projection_NonCopy!`
//!   invocation: generated function `Name`, `Kind`, `Preset`, source `Path`,
//!   `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed Rest projection macro view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Generated function name.
	pub Name: String,

	/// Container kind identifier.
	pub Kind: String,

	/// Preset identifier.
	pub Preset: String,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the source span.
	pub Digest: String,
}
