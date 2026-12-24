//! # LibraryStore::Foundation::Discard::Reason::As_Str: return the reason text

use super::*;

impl Struct {
	/// Returns the reason text.
	pub const fn As_Str(self) -> &'static str { self.0 }
}
