//! # Carrier::Ontology::Migration::Inventory::ItemRow: one derived item declaration row
//!
//! ## Contract
//!
//! - `Struct` records one current non-test item declaration: derived
//!   `TypeID` (`Crate::Module::Name`, deterministic `#n` for duplicates),
//!   `Name`, owning `Crate`, containing `Module`, source `Path`, closed
//!   `Item` kind, closed `Origin`, closed `Language`, content `Digest` (64
//!   lowercase hex) and `Line`.
//! - `Validate` refuses empty identity fields, paths and a zero line; digest
//!   shape and file resolution are enforced by `Inventory::Validate`.
//!
//! ## Limits
//!
//! - Data row only; item scanning lives in Maintain.

/// One derived item declaration row.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Current derived item identity (`Crate::Module::Name`, `#n` duplicates).
	pub TypeID: String,

	/// Declared item name.
	pub Name: String,

	/// Owning crate name.
	pub Crate: String,

	/// Containing module path inside the owning crate (empty at the crate root).
	pub Module: String,

	/// Source file path.
	pub Path: String,

	/// Closed item kind.
	pub Item: ItemKind::Enum,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// Source language.
	pub Language: Language::Enum,

	/// SHA-256 of the item source span (64 lowercase hex).
	pub Digest: String,

	/// 1-based declaration line.
	pub Line: u64,
}

impl Struct {
	/// Validates this item row identity fields.
	pub fn Validate(&self) -> Result<(), String> {
		if self.TypeID.trim().is_empty() {
			return Err(String::from(
				"an inventory item row needs a non-empty TypeID",
			));
		}

		if self.Name.trim().is_empty() {
			return Err(format!(
				"inventory item `{}` needs a non-empty Name",
				self.TypeID
			));
		}

		if self.Crate.trim().is_empty() {
			return Err(format!(
				"inventory item `{}` needs a non-empty Crate",
				self.TypeID
			));
		}

		if self.Path.trim().is_empty() {
			return Err(format!(
				"inventory item `{}` needs a non-empty Path",
				self.TypeID
			));
		}

		if self.Line == 0 {
			return Err(format!(
				"inventory item `{}` needs a positive Line",
				self.TypeID
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::{ItemKind, Language};
