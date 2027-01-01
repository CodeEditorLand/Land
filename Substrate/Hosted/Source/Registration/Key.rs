//! # Hosted::Registration::Key: the registration key value

/// One registration key: a numeric handle, a stable identifier or a selector.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {

	/// Numeric provider handle.
	Handle(u64),

	/// Stable identifier.
	Identifier(String),

	/// Document selector text.
	Selector(String),
}

impl Key {

	/// Returns the key kind.
	pub fn Kind(&self) -> Key_Kind {
		match self {
			Key::Handle(_) => Key_Kind::Handle,

			Key::Identifier(_) => Key_Kind::Identifier,

			Key::Selector(_) => Key_Kind::Selector,
		}
	}

	/// Canonical text shared with the TypeScript adapter.
	pub fn As_Str(&self) -> String {
		match self {
			Key::Handle(Value) => format!("handle:{Value}"),

			Key::Identifier(Value) => format!("identifier:{Value}"),

			Key::Selector(Value) => format!("selector:{Value}"),
		}
	}

	/// A handle key is always valid; identifier and selector text must not be
	/// empty or whitespace-only.
	pub fn Is_Valid(&self) -> bool {
		match self {
			Key::Handle(_) => true,

			Key::Identifier(Value) | Key::Selector(Value) => {
				!Value.trim().is_empty()
			},
		}
	}
}

impl std::fmt::Display for Key {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.As_Str())
	}
}

use super::Key_Kind::Key_Kind;
