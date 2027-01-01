//! # Lexeme::Test::Support::Expand_Result: expand one source to a result string
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> Result<String, String>` lexes `<Source>`, compiles the
//!   shared lexicon and expands the call through `Table::Expand::Fn`.

/// Expand one source with the shared lexicon, returning the rendered tokens or
/// the refusal.
pub fn Fn(Source:&str) -> Result<String, String> {

	let Stream =
		Source.parse::<Stream>().map_err(|Why| format!("lex error: {Why}"))?;

	let Table = Compile::Fn::Fn().expect("the shared lexicon compiles");

	let Output = Expand_Table(&Table, &From_Stream(Stream))?;

	Ok(To_Stream(&Output).to_string())
}

use proc_macro2::TokenStream as Stream;

use Lexical::Lexeme::Piece::Convert::{
	From_Stream::Fn as From_Stream,
	To_Stream::Fn as To_Stream,
};

use Lexical::Pipeline::Table::Expand::Fn as Expand_Table;

use crate::Compile;
