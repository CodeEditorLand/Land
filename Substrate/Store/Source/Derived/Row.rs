//! # LibraryStore::Derived::Row: one typed derived-knowledge record
//!
//! ## Contract
//!
//! - `Type` MUST carry the derivation `Kind`, the semantic identity `Key`, the
//!   typed `Values`, the producing `Provenance` and the optional 64-hex
//!   `Source_Digest`.
//! - `Validate` MUST refuse an empty key or provenance, a malformed source
//!   digest, an unnamed column and a duplicate column name.
//!
//! ## Limits
//!
//! - A row is a flat column record; relations are expressed by shared keys or
//!   text-list values, not nested objects.

/// One derived-knowledge row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {

	/// The derivation kind that owns the row.
	pub Kind:Kind::Enum,

	/// The semantic identity of the row within its kind.
	pub Key:String,

	/// The typed columns of the row.
	pub Values:Vec<Column::Type>,

	/// The producing verb or binary (`Maintain.StateAuthority@...`).
	pub Provenance:String,

	/// SHA-256 of the derivation inputs, or empty when the derivation has
	/// none.
	pub Source_Digest:String,
}

impl Type {

	/// Validate identity, provenance, digest shape and unique column names.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Key.is_empty() {
			return Err(format!(
				"a derived `{}` row needs a key",

				self.Kind.Name()
			));
		}

		if self.Provenance.is_empty() {
			return Err(format!(
				"derived row `{}` needs a provenance",

				self.Key
			));
		}

		if !self.Source_Digest.is_empty()

			&& (self.Source_Digest.len() != 64
				|| !self
					.Source_Digest
					.bytes()
					.all(|Each| Each.is_ascii_hexdigit()))

		{
			return Err(format!(
				"derived row `{}` source digest must be 64 hex characters or empty",

				self.Key
			));
		}

		let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

		for Each in &self.Values {
			if Each.Name.is_empty() {
				return Err(format!(
					"derived row `{}` has an unnamed column",

					self.Key
				));
			}

			if !Seen.insert(Each.Name.as_str()) {
				return Err(format!(
					"derived row `{}` repeats column `{}`",

					self.Key, Each.Name
				));
			}
		}

		Ok(())
	}
}

use bbtree::unsync::BBTreeSet;

use super::{Column, Kind};
