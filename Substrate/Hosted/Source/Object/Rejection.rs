//! # Hosted::Object::Rejection: typed refusal of an ownership operation
//!
//! ## Contract
//!
//! - `Rejection`: every refused ownership operation: `Duplicate` (a second
//!   registration for an owned object or a different-owner upsert), `Not_Owner`
//!   (an update, DOM attach or disposal by a non-owner), `Unknown` (an
//!   operation on an unregistered object), `Invalid_Key`, `Invalid_Owner`,
//!   `Dom_Conflict` (a DOM handle already associated with another object) and
//!   `Invalid_Dom` (empty or malformed handle text).
//! - `Code()` maps every refusal to an existing `Hosted::ErrorTaxonomy` code:
//!   `common.provider.registration` for ownership conflicts and
//!   `common.argument.invalid` for malformed input.
//!
//! ## Limits
//!
//! - Refusals are values, not thrown errors; callers log them with `dev_log!`
//!   or return them from their own typed boundary.

use std::fmt::{Display, Formatter, Result as Format_Result};

/// Typed refusal of one ownership operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
	/// A second registration or different-owner upsert for an owned object.
	Duplicate {
		/// Contract family slug.
		Family: String,

		/// Stable object id.
		ID: String,

		/// Owner already recorded for the object.
		Existing_Owner: String,

		/// Owner that attempted the registration.
		Attempting_Owner: String,
	},

	/// An update, DOM attach or disposal by a non-owner.
	Not_Owner {
		/// Contract family slug.
		Family: String,

		/// Stable object id.
		ID: String,

		/// Owner already recorded for the object.
		Existing_Owner: String,

		/// Owner that attempted the operation.
		Attempting_Owner: String,
	},

	/// An operation on an unregistered object.
	Unknown {
		/// Contract family slug.
		Family: String,

		/// Stable object id.
		ID: String,
	},

	/// A malformed family/id key.
	Invalid_Key {
		/// Contract family slug.
		Family: String,

		/// Stable object id.
		ID: String,

		/// Why the key was refused.
		Reason: &'static str,
	},

	/// A malformed owner identity.
	Invalid_Owner {
		/// Refused owner text.
		Owner: String,
	},

	/// A DOM handle already associated with another object.
	Dom_Conflict {
		/// Refused DOM handle.
		Handle: String,

		/// Family of the object that already owns the handle.
		Existing_Family: String,

		/// ID of the object that already owns the handle.
		Existing_ID: String,

		/// Family that attempted the association.
		Attempting_Family: String,

		/// ID that attempted the association.
		Attempting_ID: String,
	},

	/// Empty or malformed DOM handle text.
	Invalid_Dom {
		/// Refused DOM handle.
		Handle: String,

		/// Why the handle was refused.
		Reason: &'static str,
	},
}

impl Rejection {
	/// Maps the refusal to an existing `Hosted::ErrorTaxonomy` code.
	pub fn Code(&self) -> &'static str {
		match self {
			Self::Duplicate { .. }
			| Self::Not_Owner { .. }
			| Self::Unknown { .. }
			| Self::Dom_Conflict { .. } => "common.provider.registration",

			Self::Invalid_Key { .. }
			| Self::Invalid_Owner { .. }
			| Self::Invalid_Dom { .. } => "common.argument.invalid",
		}
	}
}

impl Display for Rejection {
	fn fmt(&self, Output: &mut Formatter<'_>) -> Format_Result {
		match self {
			Self::Duplicate {
				Family,

				ID,

				Existing_Owner,

				Attempting_Owner,
			} => {
				write!(
					Output,
					"duplicate ownership registration for {Family}:{ID}: owned by {Existing_Owner}, attempted by {Attempting_Owner}"
				)
			},

			Self::Not_Owner {
				Family,

				ID,

				Existing_Owner,

				Attempting_Owner,
			} => {
				write!(
					Output,
					"ownership violation for {Family}:{ID}: owned by {Existing_Owner}, attempted by {Attempting_Owner}"
				)
			},

			Self::Unknown { Family, ID } => {
				write!(Output, "unregistered object {Family}:{ID}")
			},

			Self::Invalid_Key { Family, ID, Reason } => {
				write!(Output, "invalid object key {Family}:{ID}: {Reason}")
			},

			Self::Invalid_Owner { Owner } => {
				write!(Output, "invalid owner {Owner}")
			},

			Self::Dom_Conflict {
				Handle,

				Existing_Family,

				Existing_ID,

				Attempting_Family,

				Attempting_ID,
			} => {
				write!(
					Output,
					"DOM handle {Handle} is already owned by {Existing_Family}:{Existing_ID}, attempted by {Attempting_Family}:{Attempting_ID}"
				)
			},

			Self::Invalid_Dom { Handle, Reason } => {
				write!(Output, "invalid DOM handle {Handle}: {Reason}")
			},
		}
	}
}
