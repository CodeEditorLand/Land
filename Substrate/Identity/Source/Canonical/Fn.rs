//! # Identity::Canonical::Fn: the canonical bytes of one sealed value
//!
//! ## Contract
//!
//! - `Fn(Profile, &Each) -> String`: the canonical serialisation of one sealed
//!   value under `Declared` (compact declaration-order JSON) or `Sorted`
//!   (compact JSON with sorted object keys).
//! - `MUST` keep `Value` closed to the identity record, source snapshot,
//!   configuration and `str` (mechanism: `sealed::Sealed` supertrait).
//! - Refuses an arbitrary `Serialize`, a map, a float or byte array, a `Result`
//!   and a second format (mechanism: sealed trait and `String` return).
//!
//! ## Limits
//!
//! - Does not return a `Result`; the sealed values are fixed structs whose
//!   serialisation is treated as infallible.
//! - Does not produce a pretty or human-readable form; a projection is built
//!   from this string rather than beside it.

/// The canonical serialisation of one sealed value, under one profile.
pub fn Fn<Each: Value + ?Sized>(
	Profile: Profile::IdentityProfile,

	Value: &Each,
) -> String {
	match Profile {
		Profile::IdentityProfile::Declared => {
			// Sealed values are fixed structs; serialisation cannot fail.
			M!(serde_json::to_string(Value) |> Default)
		},

		Profile::IdentityProfile::Sorted => {
			M!(serde_json::to_value(Value)
				.ok()
				.and_then(|Tree| Profile::Encoding::Fn(&Tree).ok())
				|> Default)
		},
	}
}

use super::{super::Profile, Value};
