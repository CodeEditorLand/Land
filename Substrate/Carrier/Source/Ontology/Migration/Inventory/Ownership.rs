//! # Carrier::Ontology::Migration::Inventory::Ownership: typed file/crate ownership view
//!
//! ## Contract
//!
//! - `Struct` is the typed ownership view of one derived file: `Path`,
//!   owning `Crate`, containing `ModulePath`, closed `Origin` and `Language`;
//!   `Owner` renders the crate owner.
//!
//! ## Limits
//!
//! - Derived view only; assembly lives in `Inventory::Query`.

/// One typed ownership view of one derived file.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Source file path.
	pub Path: String,

	/// Owning crate name.
	pub Crate: String,

	/// Module path inside the owning crate.
	pub ModulePath: String,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// Source language.
	pub Language: Language::Enum,
}

impl Struct {
	/// Owning crate name.
	pub fn Owner(&self) -> &str {
		self.Crate.as_str()
	}
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::Language;
