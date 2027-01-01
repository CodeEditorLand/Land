//! # Identity::Profile::Separator: the profile's separator byte
//!
//! ## Contract
//!
//! - `Enum::Separator(&self) -> u8`: the one byte between the domain and the
//!   canonical value.
//!
//! ## Limits
//!
//! - Fixed bytes: `0x0A` for `Declared`, `0x00` for `Sorted`.

impl IdentityProfile {

	/// The one byte between the domain and the canonical value.
	pub fn Separator(&self) -> u8 {
		match self {
			IdentityProfile::Declared => 0x0A,

			IdentityProfile::Sorted => 0x00,
		}
	}
}

use super::IdentityProfile;
