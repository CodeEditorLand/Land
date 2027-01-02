//! # Carrier::Ontology::Migration::Inventory::FeatureGate: typed cfg feature-gate fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `FeatureGate` fact family rows: gated
//!   `Owner` symbol identity, crate `Feature` name, `Negated` flag (from
//!   `cfg(not(feature = "..."))`), source `Path`, `Crate`, `Module`, `Line`
//!   and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed cfg feature-gate view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Gated symbol identity (derived TypeID).
	pub Owner: String,

	/// Crate feature name.
	pub Feature: String,

	/// Whether the gate is negated (`not(feature = ...)`).
	pub Negated: bool,

	/// Owning source file path.
	pub Path: String,

	/// Owning crate name.
	pub Crate: String,

	/// Containing module path.
	pub Module: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the gated source span.
	pub Digest: String,
}
