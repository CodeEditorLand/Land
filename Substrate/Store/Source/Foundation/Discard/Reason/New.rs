//! # LibraryStore::Foundation::Discard::Reason::New: build a reason from static text

impl Struct {

	/// Builds a reason from static text.
	pub const fn New(Text:&'static str) -> Self { Self(Text) }
}

use super::*;
