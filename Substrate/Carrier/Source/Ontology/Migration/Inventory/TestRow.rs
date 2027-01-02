//! # Carrier::Ontology::Migration::Inventory::TestRow: one derived test declaration row
//!
//! ## Contract
//!
//! - `Struct` records one current test declaration: owning `Path`, containing
//!   `ModulePath`, test `Name`, closed `TestKind`, `Line` and content `Digest`
//!   (64 lowercase hex).
//! - `Validate` refuses an empty path/name or a zero line; digest shape and file
//!   resolution are enforced by `Inventory::Validate`.
//!
//! ## Limits
//!
//! - Data row only; test discovery and anchor derivation live in Maintain.

/// One derived test declaration row.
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

	/// Containing module path inside the owning crate (empty at the crate root).
	pub ModulePath: String,

	/// Test declaration name or title.
	pub Name: String,

	/// Closed test declaration kind.
	pub TestKind: TestKind::Enum,

	/// 1-based declaration line.
	pub Line: u64,

	/// SHA-256 of the test declaration source span (64 lowercase hex).
	pub Digest: String,
}

impl Struct {
	/// Validates this test row identity fields.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Path.trim().is_empty() {
			return Err(String::from(
				"an inventory test row needs a non-empty Path",
			));
		}

		if self.Name.trim().is_empty() {
			return Err(format!(
				"inventory test row in `{}` needs a non-empty Name",
				self.Path
			));
		}

		if self.Line == 0 {
			return Err(format!(
				"inventory test `{}` in `{}` needs a positive Line",
				self.Name, self.Path
			));
		}

		Ok(())
	}
}

use crate::Ontology::Migration::Inventory::TestKind;
