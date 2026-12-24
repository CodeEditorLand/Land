//! # Lexical::Test::Table::Compile_Body_Parses_One_Block_Without_A_File

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::Pieces::Fn as Pieces;
use crate::Support::CompileSource::Fn as Compile_Source;

#[test]
fn Fn() {
	let Parsed =
		Compile::Body::Fn(&Pieces("atom A() = quote { a };")).expect("parses");

	assert_eq!(Parsed.Entry.len(), 1);

	assert_eq!(Parsed.Entry[0].Name, "A");

	assert!(Compile::Body::Fn(&Pieces("nonsense")).is_err());
}
