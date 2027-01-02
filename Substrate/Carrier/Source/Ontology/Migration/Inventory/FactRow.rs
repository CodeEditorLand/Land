//! # Carrier::Ontology::Migration::Inventory::FactRow: one derived typed fact row
//!
//! ## Contract
//!
//! - `Struct` records one derived fact triple under one closed `Family`:
//!   entity `Owner` (`Route/R1`, `IpcChannel/<Variant>`, `Schema/<Name>`,
//!   `Artifact/<Path>` or symbol TypeID), `Attribute` and `Value`, plus the
//!   owning source `Path`, `Crate`, `Module`, closed `Origin`, closed
//!   `Language`, `Line`, content `Digest` and family-specific `Flag`.
//! - `Key` renders the stable derived key
//!   `Fact/<Family>/<Owner>#<Attribute>`; `Validate` refuses empty
//!   identity/path/crate fields and a zero line. Digest shape, unique keys and
//!   file resolution are enforced by `Inventory::Validate`.
//!
//! ## Limits
//!
//! - Data row only; extraction and typed query views live in Maintain and the
//!   Inventory query owner.

/// One derived typed fact row.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Closed fact family.
	pub Family: FactFamily::Enum,

	/// Entity identity within the family.
	pub Owner: String,

	/// Attribute name within the entity.
	pub Attribute: String,

	/// Attribute value.
	pub Value: String,

	/// Owning source file path.
	pub Path: String,

	/// Owning crate name.
	pub Crate: String,

	/// Containing module path inside the owning crate (empty at the crate root).
	pub Module: String,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// Source language.
	pub Language: Language::Enum,

	/// 1-based source line.
	pub Line: u64,

	/// SHA-256 of the fact source span (64 lowercase hex).
	pub Digest: String,

	/// Family-specific boolean flag (feature gates: negated).
	pub Flag: bool,
}

impl Struct {
	/// Stable derived key `Fact/<Family>/<Owner>#<Attribute>`.
	pub fn Key(&self) -> String {
		format!("Fact/{}/{}#{}", self.Family.As_Str(), self.Owner, self.Attribute)
	}

	/// Validates this fact row identity fields.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Owner.trim().is_empty() {
			return Err(format!(
				"an inventory fact of family `{}` needs a non-empty Owner",
				self.Family.As_Str()
			));
		}

		if self.Attribute.trim().is_empty() {
			return Err(format!(
				"inventory fact `{}` of family `{}` needs a non-empty Attribute",
				self.Owner,
				self.Family.As_Str()
			));
		}

		if self.Path.trim().is_empty() || self.Path.contains('\\') {
			return Err(format!(
				"inventory fact `{}` needs a forward-slash Path",
				self.Owner
			));
		}

		if self.Crate.trim().is_empty() {
			return Err(format!(
				"inventory fact `{}` needs a non-empty Crate",
				self.Owner
			));
		}

		if self.Line == 0 {
			return Err(format!(
				"inventory fact `{}` needs a positive Line",
				self.Owner
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::{FactFamily, Language};
