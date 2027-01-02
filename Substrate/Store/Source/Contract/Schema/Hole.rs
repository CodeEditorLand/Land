//! # LibraryStore::Contract::Schema::Hole: a type the derivation could not resolve yet: named, with what is expected

/// A type the derivation could not resolve yet: named, with what is expected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaHole {
	pub Expected: String,

	pub Text: String,
}

use super::*;
