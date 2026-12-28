//! # Hosted::Watch::Kind: the closed change vocabulary
//!
//! ## Contract
//!
//! - `Enum`: `Create`, `Modify`, `Remove`, `Rename`.
//! - `As_Str(&self) -> &'static str`: canonical lowercase spelling.
//! - `From_Str(&str) -> Option<Self>`: maps backend spellings
//!   (`create`/`created`/`added`, `modify`/`modified`/`change`/`changed`/
//!   `updated`, `remove`/`removed`/`delete`/`deleted`, `rename`/`renamed`/
//!   `move`/`moved`), ASCII case-insensitive.
//!
//! ## Limits
//!
//! - No backend dependency: adapters classify their own event kind through
//!   `From_Str`; unknown spellings are refused with `None`.

/// One filesystem change kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {

	/// A path appeared.
	Create,

	/// A path's content or metadata changed.
	Modify,

	/// A path disappeared.
	Remove,

	/// A path moved; the event carries its new path.
	Rename,
}

impl Kind {

	/// The canonical lowercase spelling.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Self::Create => "create",

			Self::Modify => "modify",

			Self::Remove => "remove",

			Self::Rename => "rename",
		}
	}

	/// Maps a backend spelling to a kind, or `None` when unknown.
	pub fn From_Str(Text:&str) -> Option<Self> {
		match Text.to_ascii_lowercase().as_str() {
			"create" | "created" | "added" => Some(Self::Create),

			"modify" | "modified" | "change" | "changed" | "updated" => {
				Some(Self::Modify)
			},

			"remove" | "removed" | "delete" | "deleted" => Some(Self::Remove),

			"rename" | "renamed" | "move" | "moved" => Some(Self::Rename),

			_ => None,
		}
	}
}
