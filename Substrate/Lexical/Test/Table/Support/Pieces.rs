//! # Lexical::Test::Table::Support::Pieces: parse source text into lexeme pieces

pub fn Fn(Source: &str) -> Vec<Lexical::Lexeme::Piece::LexemePiece> {
	Lexical::Lexeme::Piece::Convert::From_Stream::Fn(
		Source.parse::<TokenStream>().expect("source lexes"),
	)
}

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::CompileSource::Fn as Compile_Source;
