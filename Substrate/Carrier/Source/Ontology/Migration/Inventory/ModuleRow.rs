//! # Carrier::Ontology::Migration::Inventory::ModuleRow: one derived module declaration row
//!
//! ## Contract
//!
//! - `Struct` records one module declaration owned by a source file: owning
//!   `Path`, `ParentModule`, `Name`, full `ModulePath`, `Inline` flag (inline or
//!   macro-generated module), out-of-line `Target` file, closed `Origin` and
//!   `Line`.
//! - `Validate` enforces non-empty path/name, `ModulePath == ParentModule::Name`,
//!   inline modules without a target and out-of-line modules with a target.
//!
//! ## Limits
//!
//! - Data row only; module discovery and target resolution live in Maintain.

/// One derived module declaration row.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Owning source file path.
	pub Path: String,

	/// Parent module path inside the owning crate (empty at the crate root).
	pub ParentModule: String,

	/// Declared module name.
	pub Name: String,

	/// Full module path inside the owning crate (`ParentModule::Name`).
	pub ModulePath: String,

	/// Whether the module is inline or macro-generated.
	pub Inline: bool,

	/// Target module file path for an out-of-line module; `None` when inline.
	pub Target: Option<String>,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// 1-based declaration line.
	pub Line: u64,
}

impl Struct {
	/// Validates this module row identity, path consistency and target shape.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Path.trim().is_empty() {
			return Err(String::from(
				"an inventory module row needs a non-empty Path",
			));
		}

		if self.Name.trim().is_empty() {
			return Err(format!(
				"inventory module row `{}` needs a non-empty Name",
				self.Path
			));
		}

		let Expected = match self.ParentModule.is_empty() {
			true => self.Name.clone(),

			false => format!("{}::{}", self.ParentModule, self.Name),
		};

		if self.ModulePath != Expected {
			return Err(format!(
				"inventory module `{}` in `{}` has ModulePath `{}`, expected `{}`",
				self.Name, self.Path, self.ModulePath, Expected
			));
		}

		if self.Inline && self.Target.is_some() {
			return Err(format!(
				"inline inventory module `{}` in `{}` must not carry a Target",
				self.Name, self.Path
			));
		}

		if !self.Inline
			&& self.Target.as_deref().unwrap_or("").trim().is_empty()
		{
			return Err(format!(
				"out-of-line inventory module `{}` in `{}` needs a Target",
				self.Name, self.Path
			));
		}

		if self.Line == 0 {
			return Err(format!(
				"inventory module `{}` in `{}` needs a positive Line",
				self.Name, self.Path
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
