//! # Syntactic::Summary::Type::New: New

impl super::Struct {

	/// Build a summary, keeping the language and the size.
	pub fn New(
		Language:&str,

		Items:Vec<Item>,

		Imports:Vec<String>,

		Bytes:usize,
	) -> Self {
		Self { Bytes, Imports, Items, Language:Language.to_string() }
	}
}

use serde::{Deserialize, Serialize};

use crate::Summary::Item::Struct as Item;
