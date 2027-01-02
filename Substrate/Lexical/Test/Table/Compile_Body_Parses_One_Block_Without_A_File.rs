//! # Lexical::Test::Table::Compile_Body_Parses_One_Block_Without_A_File: compile body parses one block without a file and refuses nonsense

#[test]
fn Fn() {
	let Parsed =
		Compile::Body::Fn(&Pieces("atom A() = quote { a };")).expect("parses");

	assert_eq!(Parsed.Body.Entry.len(), 1);

	assert_eq!(Parsed.Body.Entry[0].Body.Name, "A");

	assert!(Compile::Body::Fn(&Pieces("nonsense")).is_err());
}

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::{
	CompileSource::Fn as Compile_Source,
	Pieces::Fn as Pieces,
};
