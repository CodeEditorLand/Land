//! # Carrier::Ontology::Migration::Inventory::Signature: typed function/type signature view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over one `FunctionSignature` or
//!   `TypeSignature` fact family: owning `TypeID`, normalized `Signature`
//!   text, closed `Family`, source `Path`, `Crate`, `Module`, `Origin`,
//!   `Language`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed function/type signature view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Owning symbol TypeID.
	pub TypeID: String,

	/// Normalized signature text.
	pub Signature: String,

	/// Fact family (`FunctionSignature` or `TypeSignature`).
	pub Family: FactFamily::Enum,

	/// Owning source file path.
	pub Path: String,

	/// Owning crate name.
	pub Crate: String,

	/// Containing module path.
	pub Module: String,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// Source language.
	pub Language: Language::Enum,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the signature source span.
	pub Digest: String,
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::{FactFamily, Language};
