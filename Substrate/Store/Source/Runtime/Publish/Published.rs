//! # LibraryStore::Runtime::Publish::Published: what was published, as the store now holds it

/// What was published, as the store now holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishPublished {
	pub Element: String,

	pub Kind: String,

	pub At: String,

	pub Digest: String,

	pub Variant: String,
}

use super::*;
