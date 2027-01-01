//! # Identity::Schema::Fn: resolve a schema number
//!
//! ## Contract
//!
//! - `Type::Fn(u32) -> Option<Type>`: returns the schema when `Value` is in
//!   `Known` (`1` or `2`), otherwise `None`.
//! - `MUST` accept only the versions in `Known`; `1` is the published contract
//!   and `2` the successor.
//!
//! ## Limits
//!
//! - Does not interpret a schema version or choose its canonical profile.

impl IdentitySchema {

	/// The schema this number names, or none when it names one this context
	/// has not defined.
	pub fn Fn(Value:u32) -> Option<IdentitySchema> {
		match super::Known::Const.contains(&Value) {
			true => Some(IdentitySchema(Value)),

			false => None,
		}
	}
}

use super::IdentitySchema;
