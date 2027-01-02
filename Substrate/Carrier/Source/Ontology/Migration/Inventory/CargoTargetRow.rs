//! # Carrier::Ontology::Migration::Inventory::CargoTargetRow: one derived Cargo target row
//!
//! ## Contract
//!
//! - `Struct` records one Cargo target of one crate: owning `Crate`,
//!   target `Name`, closed `Kind` (`Lib`/`Bin`/`Test`/`Bench`/`Example`)
//!   and crate-relative `Path`; a test target is `Kind == Test`.
//! - `Validate` refuses empty identity fields and a non-relative or backslash
//!   path.
//!
//! ## Limits
//!
//! - Data row only; manifest discovery lives in Maintain.

/// One derived Cargo target row.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Owning crate name.
	pub Crate: String,

	/// Target name.
	pub Name: String,

	/// Closed Cargo target kind.
	pub Kind: CargoTargetKind::Enum,

	/// Crate-relative forward-slash target path.
	pub Path: String,
}

impl Struct {
	/// Validates this target row identity and path shape.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Crate.trim().is_empty() {
			return Err(String::from(
				"an inventory Cargo target needs a non-empty Crate",
			));
		}

		if self.Name.trim().is_empty() {
			return Err(format!(
				"inventory crate `{}` has a Cargo target with an empty Name",
				self.Crate
			));
		}

		if self.Path.trim().is_empty()
			|| self.Path.starts_with('/')
			|| self.Path.contains('\\')
			|| self.Path.contains("//")
		{
			return Err(format!(
				"inventory Cargo target `{}` of crate `{}` needs a relative forward-slash Path",
				self.Name, self.Crate
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Inventory::CargoTargetKind;
