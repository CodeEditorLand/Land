//! # Carrier::Ontology::Migration::Inventory::FileRow: one derived source file inventory row
//!
//! ## Contract
//!
//! - `Struct` records one first-party source file: forward-slash root-relative
//!   `Path`, owning `Crate`, module path inside the crate, closed `Language`,
//!   closed `Origin`, content `Digest` (64 lowercase hex) and `Bytes`.
//! - `Validate` refuses an empty path/crate and a non-relative or backslash path.
//!
//! ## Limits
//!
//! - Data row only; walking, hashing and origin classification live in Maintain.

/// One derived source file inventory row.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Forward-slash path relative to the Land root.
	pub Path: String,

	/// Owning crate name.
	pub Crate: String,

	/// Module path inside the owning crate (empty for the crate root).
	pub ModulePath: String,

	/// Source language.
	pub Language: Language::Enum,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// SHA-256 of the file content (64 lowercase hex).
	pub Digest: String,

	/// File size in bytes.
	pub Bytes: u64,
}

impl Struct {
	/// Validates this file row identity and path shape.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Path.trim().is_empty() {
			return Err(String::from(
				"an inventory file row needs a non-empty Path",
			));
		}

		if self.Path.starts_with('/')
			|| self.Path.contains('\\')
			|| self.Path.contains("//")
		{
			return Err(format!(
				"inventory file path `{}` must be a forward-slash relative path",
				self.Path
			));
		}

		if self.Crate.trim().is_empty() {
			return Err(format!(
				"inventory file `{}` needs a non-empty Crate",
				self.Path
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::Language;
