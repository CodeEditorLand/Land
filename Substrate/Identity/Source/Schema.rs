//! # Identity::Schema: the version a record is written against
//!
//! ## Contract
//!
//! - `Type::Current` is schema 2, the version a new capture writes.
//! - `Type::Fn(u32) -> Option<Type>`: returns the schema when `Value` is in
//!   `Known` (`1` or `2`), otherwise `None`.
//! - `Type::Value(&self) -> u32`: returns the schema number.
//! - `MUST` accept only the versions in `Known`; `1` is the published contract
//!   and `2` the successor.
//! - Refuses an unlisted version when constructing via `Type::Fn` (mechanism:
//!   `Option`) or deserialising (mechanism: `Deserialize` returns an error).
//!
//! ## Limits
//!
//! - Does not interpret a schema version or choose its canonical profile; the
//!   record and `Domain` consumers do.
//! - A non-integer wire value is refused by serde before `Type::Fn` runs.
//!
//! Implementation detail: `Known` is used by `Fn` and `Deserialize` alone.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The schema versions this context can read.
const Known:[u32; 2] = [1, 2];

/// The schema number of one identity record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Type(u32);

impl Type {

	/// The schema a new capture writes.
	pub const Current:Type = Type(2);

	/// The schema this number names, or none when it names one this context
	/// has not defined.
	pub fn Fn(Value:u32) -> Option<Type> {
		match Known.contains(&Value) {
			true => Some(Type(Value)),

			false => None,
		}
	}

	/// The number itself.
	pub fn Value(&self) -> u32 { self.0 }
}

impl std::fmt::Display for Type {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}", self.0)
	}
}

impl Serialize for Type {

	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		Serializer.serialize_u32(self.0)
	}
}

impl<'De> Deserialize<'De> for Type {

	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<Type, Each::Error> {
		let Value = u32::deserialize(Deserializer)?;

		match Type::Fn(Value) {
			Some(Each) => Ok(Each),

			None => {
				Err(serde::de::Error::custom(format!(
					"{Value} is not a schema this context defines"
				)))
			},
		}
	}
}
