//! # Identity::Canonical: the one byte string a digest is taken over
//!
//! ## Contract
//!
//! - `Value`: the sealed trait for values this context may seal.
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
//!
//! Because: a digest over a hand-assembled string drifts when a field is
//! renamed, a key is reordered or a separator differs in another language,
//! and both sides still produce 64 characters.
//!
//! Implementation detail: `sealed` is the trait that keeps `Value` closed,
//! and the `str` implementation is here because a lockfile is text rather
//! than a struct.

/// The private sealing module that keeps `Value` closed to this crate.
pub mod sealed {
	/// The private marker that keeps `Value` closed to this crate.
	pub trait Sealed {}
}

use serde::Serialize;

/// A value this context may seal.
pub trait Value: Serialize + sealed::Sealed {}

/// The canonical serialisation of one sealed value, under one profile.
pub fn Fn<Each:Value + ?Sized>(
	Profile:super::Profile::Enum,

	Value:&Each,
) -> String {

	match Profile {
		super::Profile::Enum::Declared => {
			// Sealed values are fixed structs; serialisation cannot fail.
			M!(serde_json::to_string(Value) |> Default)
		},

		super::Profile::Enum::Sorted => {
			M!(serde_json::to_value(Value)
				.ok()
				.and_then(|Tree| super::Profile::Encoding::Fn(&Tree).ok())
				|> Default)
		},
	}
}

impl sealed::Sealed for str {}

impl Value for str {}
