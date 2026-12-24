//! # Lexical::Pipeline::Compile::All: All

use proc_macro2::{Group as Pm_Group, TokenStream as Stream, TokenTree};

use crate::Pipeline::Compile::Collect::Fn as Collect;
use crate::Declare::Block::Fn::Fn as Parse_Block;
use crate::Pipeline::Table::From_Block::Fn as From_Block;
use crate::Pipeline::Table::Struct as Table;
use crate::Lexeme::Piece as Piece;

/// Every `L!` block in one source file, compiled in source order.
pub fn Fn(Source:&str) -> Result<Vec<Table>, String> {
	let Stream =
		Source.parse::<Stream>().map_err(|Why| format!("lex error: {Why}"))?;

	let mut Groups:Vec<Pm_Group> = Vec::new();

	Collect(&Stream, &mut Groups);

	let mut Output = Vec::new();

	for Group in Groups {
		Output
			.push(From_Block(Parse_Block(&Piece::Convert::From_Group::Fn(&Group).Pieces)?)?);
	}

	Ok(Output)
}
