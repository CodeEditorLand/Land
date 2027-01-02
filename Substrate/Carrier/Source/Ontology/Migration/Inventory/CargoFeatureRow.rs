//! # Carrier::Ontology::Migration::Inventory::CargoFeatureRow: one derived Cargo feature row
//!
//! ## Contract
//!
//! - `Struct` records one `[features]` entry of one crate: owning `Crate`,
//!   feature `Name` and whether cargo enables it by default (the feature is
//!   named `default` or appears in the `default` feature list).
//! - `Validate` refuses an empty crate or feature name.
//!
//! ## Limits
//!
//! - Data row only; manifest discovery lives in Maintain.

/// One derived Cargo feature row.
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

	/// Feature name.
	pub Name: String,

	/// Whether the feature is enabled by default.
	pub Default: bool,
}

impl Struct {
	/// Validates this feature row identity fields.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Crate.trim().is_empty() {
			return Err(String::from(
				"an inventory feature row needs a non-empty Crate",
			));
		}

		if self.Name.trim().is_empty() {
			return Err(format!(
				"inventory crate `{}` needs a non-empty feature Name",
				self.Crate
			));
		}

		Ok(())
	}
}
