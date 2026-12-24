//! # LibraryStore::Foundation::Discard::Reason::New: build a reason from static text

use super::*;

impl Struct {
	/// Builds a reason from static text.
	pub const fn New(Text:&'static str) -> Self { Self(Text) }
}
