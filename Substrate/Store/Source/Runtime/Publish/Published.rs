//! # LibraryStore::Runtime::Publish::Published

use super::*;

/// What was published, as the store now holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	pub Element:String,

	pub Kind:String,

	pub At:String,

	pub Digest:String,

	pub Variant:String,
}
