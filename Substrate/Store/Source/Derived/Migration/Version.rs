//! # LibraryStore::Derived::Migration::Version: parse a stored schema tag into its version
//!
//! ## Contract
//!
//! - `Fn(<Kind>, <Stored>) -> Result<u32, String>` MUST parse the suffix of
//!   `Land.Derived.<Kind>/<version>`; a tag for another kind or a non-numeric
//!   suffix MUST be refused with a message naming the stored schema.
//!
//! ## Limits
//!
//! - Parsing only; the declared current version comes from
//!   `Derived::Schema::For`.

/// Parse the schema version out of one stored metadata tag.
pub fn Fn(Kind: Kind::DerivedKindEnum, Stored: &str) -> Result<u32, String> {
	let Prefix = format!("Land.Derived.{}/", Kind.Name());

	match Stored.strip_prefix(Prefix.as_str()) {
		Some(Suffix) => Suffix.parse::<u32>().map_err(|_| {
			format!(
				"derived kind `{}` metadata schema `{Stored}` is not a versioned schema tag",

				Kind.Name()
			)
		}),

		None => {
			Err(format!(
				"derived kind `{}` metadata schema `{Stored}` is not `{Prefix}<version>`",

				Kind.Name()
			))
		},
	}
}

use crate::Derived::Kind;
