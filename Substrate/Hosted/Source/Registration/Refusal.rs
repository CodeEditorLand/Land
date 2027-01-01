//! # Hosted::Registration::Refusal: the typed registration refusal diagnostic

/// Typed diagnostic returned when a registration operation is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
	/// Why the operation was refused.
	pub Kind: Refusal_Kind,

	/// Stable dotted diagnostic code.
	pub Code: &'static str,

	/// Family name the operation targeted.
	pub Family: String,

	/// Canonical key text the operation targeted.
	pub Key: String,

	/// Owner that already holds the key, when one does.
	pub Existing_Owner: Option<String>,

	/// Owner that attempted the operation, when one did.
	pub Attempted_Owner: Option<String>,

	/// Human-readable diagnostic message.
	pub Message: String,
}

impl Refusal {
	/// Refuses a key that is already registered.
	pub fn Duplicate(
		Family: &str,

		Key: &Key,

		Existing_Owner: &str,

		Attempted_Owner: &str,
	) -> Self {
		let Key_Text = Key.As_Str();

		Self {
			Kind: Refusal_Kind::Duplicate,

			Code: Refusal_Kind::Duplicate.Code(),

			Family: Family.to_string(),

			Key: Key_Text.clone(),

			Existing_Owner: Some(Existing_Owner.to_string()),

			Attempted_Owner: Some(Attempted_Owner.to_string()),

			Message: format!(
				"provider registration '{Key_Text}' for family '{Family}' is \
				 already owned by '{Existing_Owner}'; '{Attempted_Owner}' was \
				 refused"
			),
		}
	}

	/// Refuses an owner-checked removal when another owner holds the key.
	pub fn Not_Owner(
		Family: &str,

		Key: &Key,

		Existing_Owner: &str,

		Attempted_Owner: &str,
	) -> Self {
		let Key_Text = Key.As_Str();

		Self {
			Kind: Refusal_Kind::Not_Owner,

			Code: Refusal_Kind::Not_Owner.Code(),

			Family: Family.to_string(),

			Key: Key_Text.clone(),

			Existing_Owner: Some(Existing_Owner.to_string()),

			Attempted_Owner: Some(Attempted_Owner.to_string()),

			Message: format!(
				"provider registration '{Key_Text}' for family '{Family}' is \
				 owned by '{Existing_Owner}', not '{Attempted_Owner}'"
			),
		}
	}

	/// Refuses an operation on an unregistered key.
	pub fn Unknown(Family: &str, Key: &Key) -> Self {
		let Key_Text = Key.As_Str();

		Self {
			Kind: Refusal_Kind::Unknown,

			Code: Refusal_Kind::Unknown.Code(),

			Family: Family.to_string(),

			Key: Key_Text.clone(),

			Existing_Owner: None,

			Attempted_Owner: None,

			Message: format!(
				"provider registration '{Key_Text}' for family '{Family}' is \
				 not registered"
			),
		}
	}

	/// Refuses an invalid family, key or owner.
	pub fn Invalid(Family: &str, Key: &str, Reason: &str) -> Self {
		Self {
			Kind: Refusal_Kind::Invalid,

			Code: Refusal_Kind::Invalid.Code(),

			Family: Family.to_string(),

			Key: Key.to_string(),

			Existing_Owner: None,

			Attempted_Owner: None,

			Message: format!(
				"provider registration for family '{Family}' is invalid: \
				 {Reason}"
			),
		}
	}

	/// Refuses a key whose kind does not match the family's declared kind.
	pub fn Key_Kind(Family: &str, Key: &Key, Expected: Key_Kind) -> Self {
		let Key_Text = Key.As_Str();

		let Actual = Key.Kind();

		Self {
			Kind: Refusal_Kind::Key_Kind,

			Code: Refusal_Kind::Key_Kind.Code(),

			Family: Family.to_string(),

			Key: Key_Text.clone(),

			Existing_Owner: None,

			Attempted_Owner: None,

			Message: format!(
				"provider registration key '{Key_Text}' for family '{Family}' \
				 must be kind '{}', not '{}'",
				Expected.As_Str(),
				Actual.As_Str()
			),
		}
	}
}

impl std::fmt::Display for Refusal {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Message)
	}
}

impl std::error::Error for Refusal {}

use super::{Key::Key, Key_Kind::Key_Kind, Refusal_Kind::Refusal_Kind};
