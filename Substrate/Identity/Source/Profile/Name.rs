//! # Identity::Profile::Name: the profile's name
//!
//! ## Contract
//!
//! - `Enum::Name(&self) -> &'static str`: the profile name used in a schema-2
//!   domain namespace.
//!
//! ## Limits
//!
//! - Fixed names: `Declared`, `Sorted`.

impl Enum {

	/// The profile's name, as a schema-2 domain namespace spells it.
	pub fn Name(&self) -> &'static str {
		match self {
			Enum::Declared => "Declared",

			Enum::Sorted => "Sorted",
		}
	}
}

use super::Enum;
