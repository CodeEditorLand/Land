//! # Lexical::Declare::Folder::New: New

use crate::Declare::Block::Declaration::Struct as Declaration;
use crate::Declare::Index::Struct as Index;

impl<'a> super::Struct<'a> {
	/// Build a folder and its lookup index.
	pub fn New(Atom:&'a [Declaration], Shape:&'a [&'a Declaration]) -> Self {
		let Lookup = Index::New(Atom, Shape);

		Self { Atom, Lookup, Shape }
	}
}
