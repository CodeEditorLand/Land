//! # Carrier::Ontology::Migration::Inventory::CrateRow: one derived crate owner row
//!
//! ## Contract
//!
//! - `Struct` records one first-party Cargo crate owner discovered from its
//!   `Cargo.toml`: package `Name`, root-relative `Dir`, crate-relative
//!   `SourceRoot` and the crate-relative `Lib` entry file when the crate
//!   declares or owns one.
//! - `Validate` refuses empty names/paths and a backslash or absolute `Dir`.
//!
//! ## Limits
//!
//! - Data row only; manifest discovery lives in Maintain.

/// One derived crate owner row.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Cargo package name.
	pub Name: String,

	/// Forward-slash root-relative crate directory.
	pub Dir: String,

	/// Crate-relative source root directory (empty when the lib lives in the crate root).
	pub SourceRoot: String,

	/// Crate-relative lib entry file, when the crate owns one.
	pub Lib: Option<String>,
}

impl Struct {
	/// Validates this crate row identity and path shape.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Name.trim().is_empty() {
			return Err(String::from(
				"an inventory crate row needs a non-empty Name",
			));
		}

		if self.Dir.trim().is_empty()
			|| self.Dir.starts_with('/')
			|| self.Dir.contains('\\')
			|| self.Dir.contains("//")
		{
			return Err(format!(
				"inventory crate `{}` needs a forward-slash relative Dir",
				self.Name
			));
		}

		if self.SourceRoot.contains('\\') || self.SourceRoot.starts_with('/') {
			return Err(format!(
				"inventory crate `{}` source root `{}` must be a relative forward-slash path",
				self.Name, self.SourceRoot
			));
		}

		if self.Lib.as_deref().is_some_and(|Each| Each.trim().is_empty()) {
			return Err(format!(
				"inventory crate `{}` Lib must be non-empty when present",
				self.Name
			));
		}

		Ok(())
	}
}
