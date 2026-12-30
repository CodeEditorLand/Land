//! # Hosted::Object::Owner: the single owner identity of an object
//!
//! ## Contract
//!
//! - `Owner`: the one owner of a registered object: `extension:<id>` for an
//!   extension-owned object, `stock:renderer` for a stock renderer object,
//!   `mountain:<subsystem>` or `core:<subsystem>` for a host-owned object, and
//!   `test:<name>` for a test fixture.
//! - `As_Str()` returns the stored owner text; `Is_Valid()` refuses empty,
//!   whitespace-only and control-character owner text.
//!
//! ## Limits
//!
//! - Owner text is opaque; this type does not parse the `kind:name` prefix.

use std::fmt::{Display, Formatter, Result as Format_Result};

/// The single owner identity of one object.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Owner(String);

impl Owner {

	/// Creates an owner from its stable text.
	pub fn New(Text:&str) -> Self { Self(Text.to_string()) }

	/// Returns the stored owner text.
	pub fn As_Str(&self) -> &str { &self.0 }

	/// Reports whether the owner text is non-empty and printable.
	pub fn Is_Valid(&self) -> bool {
		!self.0.trim().is_empty()

			&& !self.0.chars().any(|Character| Character.is_control())
	}
}

impl From<&str> for Owner {

	fn from(Text:&str) -> Self { Self::New(Text) }
}

impl From<String> for Owner {

	fn from(Text:String) -> Self { Self(Text) }
}

impl Display for Owner {

	fn fmt(&self, Output:&mut Formatter<'_>) -> Format_Result {
		Output.write_str(&self.0)
	}
}
