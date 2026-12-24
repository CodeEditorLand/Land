//! # LibraryStore::Contract::Schema::Hole

use super::*;

/// A type the derivation could not resolve yet: named, with what is expected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub Expected:String,

	pub Text:String,
}
