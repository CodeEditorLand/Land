//! # Hosted::Registration::Refusal_Kind: why a registration was refused

/// The typed reason a registration operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Refusal_Kind {

	/// The key is already registered.
	Duplicate,

	/// The key is registered by another owner.
	Not_Owner,

	/// The key is not registered.
	Unknown,

	/// The family, key or owner is invalid.
	Invalid,

	/// The key kind does not match the family's declared key kind.
	Key_Kind,
}

impl Refusal_Kind {

	/// Stable dotted diagnostic code shared with the TypeScript adapter.
	pub const fn Code(self) -> &'static str {
		match self {
			Refusal_Kind::Duplicate => "provider.registration.duplicate",

			Refusal_Kind::Not_Owner => "provider.registration.not-owner",

			Refusal_Kind::Unknown => "provider.registration.unknown",

			Refusal_Kind::Invalid => "provider.registration.invalid",

			Refusal_Kind::Key_Kind => "provider.registration.key-kind",
		}
	}

	/// Canonical word shared with the TypeScript adapter.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Refusal_Kind::Duplicate => "duplicate",

			Refusal_Kind::Not_Owner => "not-owner",

			Refusal_Kind::Unknown => "unknown",

			Refusal_Kind::Invalid => "invalid",

			Refusal_Kind::Key_Kind => "key-kind",
		}
	}
}
