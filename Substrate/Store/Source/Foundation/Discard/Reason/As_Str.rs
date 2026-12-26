//! # LibraryStore::Foundation::Discard::Reason::As_Str: return the reason text

impl Struct {

	/// Returns the reason text.
	pub const fn As_Str(self) -> &'static str { self.0 }
}

use super::*;
