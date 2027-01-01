//! # Identity::Profile::Canonical: canonical bytes of a JSON tree
//!
//! ## Contract
//!
//! - `Enum::Canonical(&self, <Value>) ->
//!   Error::Result::ErrorResultType<String>`: encodes a JSON tree under the
//!   profile; `Declared` serialises it as it stands and `Sorted` uses
//!   `Encoding::Fn`.
//!
//! ## Limits
//!
//! - `Declared` does not sort object keys or validate portable integers.

impl IdentityProfile {
	/// The profile's canonical bytes of a JSON tree.
	///
	/// The Declared arm serialises the tree as it stands: declaration order is
	/// a property of a typed record, and a tree has none. The Sorted arm is the
	/// published sorted contract and validates the tree it is given.
	///
	/// # Errors
	///
	/// Returns `Error::IdentityErrorEnum::Refused` when the `Sorted` encoding
	/// refuses the tree or when `serde_json` cannot serialise the `Declared`
	/// form.
	pub fn Canonical(
		&self,

		Value: &serde_json::Value,
	) -> super::super::Error::Result::ErrorResultType<String> {
		match self {
			IdentityProfile::Declared => {
				serde_json::to_string(Value).map_err(|Each| {
					super::super::Error::IdentityErrorEnum::Refused(format!(
						"Identity::Profile: a JSON tree serialises: {Each}"
					))
				})
			},

			IdentityProfile::Sorted => super::Encoding::Fn(Value),
		}
	}
}

use super::IdentityProfile;
