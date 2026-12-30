//! # Eliminate::Contract::Options::New: the rules an inlining pass starts from

impl Struct {

	/// The rules an inlining pass starts from.
	///
	/// An inherent constructor rather than a `Default` impl: the trait
	/// method spelling is lowercase and every identifier here is PascalCase.
	pub fn Default() -> Self {
		Self { InlineComments:false, MaxSize:Size::Const }
	}
}

use crate::Fallback::Size;

use super::Struct;
