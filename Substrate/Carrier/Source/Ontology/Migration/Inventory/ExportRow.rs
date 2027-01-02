//! # Carrier::Ontology::Migration::Inventory::ExportRow: one derived export row
//!
//! ## Contract
//!
//! - `Struct` records one current export: owning `Path`, `Crate`,
//!   containing `Module`, closed `Language`, closed `Origin`, exported
//!   `Name` (`*` or `default` allowed), `Source` module specifier or
//!   re-exported path (empty for a local exported declaration), `Line` and
//!   content `Digest` (64 lowercase hex).
//! - `Validate` refuses empty identity fields, a backslash path and a zero
//!   line; digest shape and file resolution are enforced by
//!   `Inventory::Validate`.
//!
//! ## Limits
//!
//! - Data row only; export scanning lives in Maintain.

/// One derived export row.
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

	/// Exported name (`*`, `default` or a symbol).
	pub Name: String,

	/// Module specifier or re-exported path; empty for a local export.
	pub Source: String,

	/// 1-based export line.
	pub Line: u64,

	/// SHA-256 of the export declaration span (64 lowercase hex).
	pub Digest: String,
}

impl Struct {
	/// Validates this export row identity fields.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Path.trim().is_empty() || self.Path.contains('\\') {
			return Err(String::from(
				"an inventory export row needs a forward-slash Path",
			));
		}

		if self.Crate.trim().is_empty() {
			return Err(format!(
				"inventory export in `{}` needs a non-empty Crate",
				self.Path
			));
		}

		if self.Name.trim().is_empty() {
			return Err(format!(
				"inventory export in `{}` needs a non-empty Name",
				self.Path
			));
		}

		if self.Line == 0 {
			return Err(format!(
				"inventory export `{}` in `{}` needs a positive Line",
				self.Name, self.Path
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::Language;
