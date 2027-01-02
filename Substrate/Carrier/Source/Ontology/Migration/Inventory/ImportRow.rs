//! # Carrier::Ontology::Migration::Inventory::ImportRow: one derived import binding row
//!
//! ## Contract
//!
//! - `Struct` records one current import binding: owning `Path`, `Crate`,
//!   containing `Module`, closed `Language`, closed `Origin`, local binding
//!   `Name`, imported `Source` path or module specifier, `Line` and content
//!   `Digest` (64 lowercase hex); a side-effect import records `Name` `*`.
//! - `Validate` refuses empty identity fields, a missing source, a backslash
//!   path and a zero line; digest shape and file resolution are enforced by
//!   `Inventory::Validate`.
//!
//! ## Limits
//!
//! - Data row only; import scanning lives in Maintain.

/// One derived import binding row.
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

	/// Owning crate name.
	pub Crate: String,

	/// Containing module path inside the owning crate (empty at the crate root).
	pub Module: String,

	/// Source language.
	pub Language: Language::Enum,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// Local binding name (or `*` for a side-effect import).
	pub Name: String,

	/// Imported path or module specifier.
	pub Source: String,

	/// 1-based import line.
	pub Line: u64,

	/// SHA-256 of the import declaration span (64 lowercase hex).
	pub Digest: String,
}

impl Struct {
	/// Validates this import row identity fields.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Path.trim().is_empty() || self.Path.contains('\\') {
			return Err(String::from(
				"an inventory import row needs a forward-slash Path",
			));
		}

		if self.Crate.trim().is_empty() {
			return Err(format!(
				"inventory import in `{}` needs a non-empty Crate",
				self.Path
			));
		}

		if self.Name.trim().is_empty() {
			return Err(format!(
				"inventory import in `{}` needs a non-empty Name",
				self.Path
			));
		}

		if self.Source.trim().is_empty() {
			return Err(format!(
				"inventory import `{}` in `{}` needs a non-empty Source",
				self.Name, self.Path
			));
		}

		if self.Line == 0 {
			return Err(format!(
				"inventory import `{}` in `{}` needs a positive Line",
				self.Name, self.Path
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::Language;
