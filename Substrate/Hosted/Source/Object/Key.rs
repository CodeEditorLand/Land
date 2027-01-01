//! # Hosted::Object::Key: the stable per-object key
//!
//! ## Contract
//!
//! - `Key`: one object identity across every family: `Family` is the contract
//!   family slug (for example `status-item`) and `ID` is the stable object id
//!   or handle text.
//! - `Text()` renders the canonical `<Family>:<ID>` registry key.
//! - `Is_Valid()` refuses an empty family or id, a family that is not a
//!   lowercase kebab slug, and an id containing whitespace, a path separator or
//!   a control character.
//!
//! ## Limits
//!
//! - `ID` is opaque text; the contract (`Common::ObjectOwnership`) owns each
//!   family's id shape and DOM prefix.

/// Stable per-object key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {

	/// Contract family slug, for example `status-item`.
	pub Family:String,

	/// Stable object id or handle text.
	pub ID:String,
}

impl Key {

	/// Creates a key from its family slug and stable id.
	pub fn New(Family:&str, ID:&str) -> Self {
		Self { Family:Family.to_string(), ID:ID.to_string() }
	}

	/// Renders the canonical `<Family>:<ID>` registry key.
	pub fn Text(&self) -> String { format!("{}:{}", self.Family, self.ID) }

	/// Reports whether the family and id are valid non-empty tokens.
	pub fn Is_Valid(&self) -> bool {
		Family_Is_Valid(&self.Family) && ID_Is_Valid(&self.ID)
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
pub fn ID_Is_Valid(ID:&str) -> bool {

	!ID.is_empty()

		&& ID.chars().all(|Character| {
			!Character.is_whitespace()

				&& !Character.is_control()

				&& Character != '/'
				&& Character != '\\'
		})
}
