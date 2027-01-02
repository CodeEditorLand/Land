//! # Carrier::Ontology::Migration::Inventory::Route: typed route fact view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `Route` fact family rows of one
//!   authored route descriptor: numbered `ID`, the five dimensions (`Shell`,
//!   `Workbench`, `ExtensionHost`, `Transport`), closed policy label
//!   (`Policy`), lifecycle `Status`, `Title`, source `Path`, `Line` and
//!   `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; route extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed route view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Route identity (for example `R1`).
	pub ID: String,

	/// Shell dimension.
	pub Shell: String,

	/// Workbench dimension.
	pub Workbench: String,

	/// Extension-host dimension.
	pub ExtensionHost: String,

	/// Transport dimension.
	pub Transport: String,

	/// Closed route policy label.
	pub Policy: String,

	/// Lifecycle status label.
	pub Status: String,

	/// One-line route title.
	pub Title: String,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the route row source span.
	pub Digest: String,
}
