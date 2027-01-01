//! # Lexical::Declare::Folder::New: New

impl<'a> super::DeclareFolder<'a> {
	/// Build a folder and its lookup index.
	pub fn New(Atom: &'a [Declaration], Shape: &'a [&'a Declaration]) -> Self {
		let Lookup = Index::New(Atom, Shape);

		Self { Atom, Lookup, Shape }
	}
}

use crate::Declare::{
	Block::Declaration::BlockDeclaration as Declaration,
	Index::DeclareIndex as Index,
};
