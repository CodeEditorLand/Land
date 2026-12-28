//! # Hosted::Registration::Key_Kind: the registration key kind

/// The kind of a registration key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key_Kind {

	/// Numeric provider handle.
	Handle,

	/// Stable identifier (provider id, view id, debug type, owner id, ...).
	Identifier,

	/// Document selector text.
	Selector,
}

impl Key_Kind {

	/// Canonical lowercase word shared with the TypeScript adapter.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Key_Kind::Handle => "handle",

			Key_Kind::Identifier => "identifier",

			Key_Kind::Selector => "selector",
		}
	}

	/// Parses the canonical lowercase word.
	pub fn From_Str(Text:&str) -> Option<Self> {
		match Text {
			"handle" => Some(Key_Kind::Handle),

			"identifier" => Some(Key_Kind::Identifier),

			"selector" => Some(Key_Kind::Selector),

			_ => None,
		}
	}
}

impl std::fmt::Display for Key_Kind {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(self.As_Str())
	}
}
