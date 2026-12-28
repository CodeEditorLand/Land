//! # Hosted::Object::Key: the stable per-object key
//!
//! ## Contract
//!
//! - `Key`: one object identity across every family: `Family` is the contract
//!   family slug (for example `status-item`) and `Id` is the stable object id
//!   or handle text.
//! - `Text()` renders the canonical `<Family>:<Id>` registry key.
//! - `Is_Valid()` refuses an empty family or id, a family that is not a
//!   lowercase kebab slug, and an id containing whitespace, a path separator or
//!   a control character.
//!
//! ## Limits
//!
//! - `Id` is opaque text; the contract (`Common::ObjectOwnership`) owns each
//!   family's id shape and DOM prefix.

/// Stable per-object key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {

	/// Contract family slug, for example `status-item`.
	pub Family:String,

	/// Stable object id or handle text.
	pub Id:String,
}

impl Key {

	/// Creates a key from its family slug and stable id.
	pub fn New(Family:&str, Id:&str) -> Self {
		Self { Family:Family.to_string(), Id:Id.to_string() }
	}

	/// Renders the canonical `<Family>:<Id>` registry key.
	pub fn Text(&self) -> String { format!("{}:{}", self.Family, self.Id) }

	/// Reports whether the family and id are valid non-empty tokens.
	pub fn Is_Valid(&self) -> bool {
		Family_Is_Valid(&self.Family) && Id_Is_Valid(&self.Id)
	}
}

/// Whether a contract family slug is a non-empty lowercase kebab token.
pub fn Family_Is_Valid(Family:&str) -> bool {

	!Family.is_empty()

		&& !Family.starts_with('-')

		&& !Family.ends_with('-')

		&& Family.bytes().all(|Byte| {
			Byte.is_ascii_lowercase() || Byte.is_ascii_digit() || Byte == b'-'
		})
}

/// Whether an object id is non-empty printable text without path separators.
pub fn Id_Is_Valid(Id:&str) -> bool {

	!Id.is_empty()

		&& Id.chars().all(|Character| {
			!Character.is_whitespace()

				&& !Character.is_control()

				&& Character != '/'
				&& Character != '\\'
		})
}
