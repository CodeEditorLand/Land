//! # Carrier::Ontology::Migration::Inventory::NoticeKind: typed Notice-kind macro fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `NoticeKind` fact family rows of one
//!   `Define_Notice_Kind!` invocation: kind `Name`, `Label`, `Body` type text,
//!   source `Path`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed Notice-kind macro view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Kind type name.
	pub Name: String,

	/// Notice label.
	pub Label: String,

	/// Body type text.
	pub Body: String,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the source span.
	pub Digest: String,
}
