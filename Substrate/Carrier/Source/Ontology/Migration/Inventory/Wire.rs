//! # Carrier::Ontology::Migration::Inventory::Wire: typed IPC channel/event wire view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `IpcChannel` or `IpcEvent` fact
//!   rows: variant `Name`, canonical wire string, closed `Family`, source
//!   `Path`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed IPC channel/event wire view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Variant name (for example `CocoonExtensionActivated`).
	pub Name: String,

	/// Canonical wire string.
	pub Wire: String,

	/// Fact family (`IpcChannel` or `IpcEvent`).
	pub Family: FactFamily::Enum,

	/// Owning source file path.
	pub Path: String,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the wire row source span.
	pub Digest: String,
}

use crate::Ontology::Migration::Inventory::FactFamily;
