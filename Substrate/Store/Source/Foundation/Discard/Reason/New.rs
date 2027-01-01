//! # LibraryStore::Foundation::Discard::Reason::New: build a reason from static text

impl DiscardReasonRow {

	/// Builds a reason from static text.
	pub const fn New(Text:&'static str) -> Self { Self(Text) }
}

use super::*;
