//! # Identity::Coverage: how much of a domain was captured, and its digest
//!
//! ## Contract
//!
//! - `Enum`: four coverage states: `Complete(Digest)`, `Partial(Digest)`,
//!   `Unresolved` and `NotApplicable`.
//! - `Enum::Digest(&self) -> Option<&Digest::Type>`: the digest for `Complete`
//!   and `Partial`, `None` otherwise.
//! - `Enum::Word(&self) -> &'static str`: the wire word for the variant.
//! - `MUST` carry a digest only in `Complete` and `Partial` (mechanism: enum
//!   variants; `Unresolved` and `NotApplicable` have no payload).
//! - `MUST` serialise as the v1 domain object with `Digest` and `Coverage` keys
//!   and decode through `Digest::Parse` (mechanism: `Serialize` and
//!   `Deserialize` impls).
//! - Refuses a non-digest under `Complete` or `Partial`, a non-empty digest
//!   under `Unresolved` or `NotApplicable`, and an unknown coverage word
//!   (mechanism: `Result` with `serde::de::Error::custom`).
//!
//! ## Limits
//!
//! - Does not express coverage as a percentage; four words only.
//! - Does not default a missing coverage.
//! - Does not accept a fifth word or a synonym.
//!
//! Because: a digest beside the coverage as a `String` let `Unresolved` and
//! `Complete` both carry an empty string, while the enum makes the digest an
//! argument of only the variants that have one.
//!
//! Implementation detail: `Wire`, `Held` and `Nothing` are used by the serde
//! implementations alone. The wire shape is the published v1 domain object,
//! which is why the coverage serialises as its domain rather than a bare
//! word.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

/// How much of one domain the capture established, with its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// Every input this domain claims was observed.
	Complete(super::Digest::Type),

	/// Some inputs were observed and others are known to be missing.
	Partial(super::Digest::Type),

	/// Nothing could be established, so the domain carries no digest.
	Unresolved,

	/// The domain does not apply to this build.
	NotApplicable,
}

impl Enum {
	/// The digest behind this domain, or none when it established nothing.
	pub fn Digest(&self) -> Option<&super::Digest::Type> {
		match self {
			Enum::Complete(Each) | Enum::Partial(Each) => Some(Each),

			Enum::Unresolved | Enum::NotApplicable => None,
		}
	}

	/// The word this coverage is spelled by.
	pub fn Word(&self) -> &'static str {
		match self {
			Enum::Complete(_) => "Complete",

			Enum::Partial(_) => "Partial",

			Enum::Unresolved => "Unresolved",

			Enum::NotApplicable => "NotApplicable",
		}
	}
}

/// The published v1 domain object, read back.
#[derive(Deserialize)]
struct Wire {
	/// The digest text, empty for the variants that have none.
	Digest:String,

	/// The coverage word.
	Coverage:String,
}

/// The digest one of the two variants that carry one states.
fn Held(Text:&str) -> Result<super::Digest::Type, String> {
	match super::Digest::Type::Parse(Text) {
		Some(Each) => Ok(Each),

		None => {
			Err(format!("{Text:?} is not 64 lowercase hexadecimal characters"))
		},
	}
}

/// Refuse a digest stated by a coverage that has none.
fn Nothing(Text:&str) -> Result<(), String> {
	match Text.is_empty() {
		true => Ok(()),

		false => {
			Err(format!("{Text:?} is stated for a coverage that has no digest"))
		},
	}
}

impl Serialize for Enum {
	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		use serde::ser::SerializeStruct;

		let mut Out = Serializer.serialize_struct("Domain", 2)?;

		Out.serialize_field(
			"Digest",
			match self.Digest() {
				Some(Each) => Each.Text(),

				None => "",
			},
		)?;

		Out.serialize_field("Coverage", self.Word())?;

		Out.end()
	}
}

impl<'De> Deserialize<'De> for Enum {
	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<Enum, Each::Error> {
		let Wire { Digest, Coverage } = Wire::deserialize(Deserializer)?;

		let Out = match Coverage.as_str() {
			"Complete" => {
				Enum::Complete(Held(&Digest).map_err(Each::Error::custom)?)
			},

			"Partial" => {
				Enum::Partial(Held(&Digest).map_err(Each::Error::custom)?)
			},

			"Unresolved" => {
				Nothing(&Digest).map_err(Each::Error::custom)?;

				Enum::Unresolved
			},

			"NotApplicable" => {
				Nothing(&Digest).map_err(Each::Error::custom)?;

				Enum::NotApplicable
			},

			Other => {
				return Err(Each::Error::custom(format!(
					"{Other:?} is not a coverage word"
				)));
			},
		};

		Ok(Out)
	}
}
