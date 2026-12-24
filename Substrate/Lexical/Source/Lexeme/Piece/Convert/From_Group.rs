//! # Lexical::Lexeme::Piece::Convert::From_Group: From_Group

/// Convert one proc-macro group into a Lexical group.
pub fn Fn(Group:&Pm_Group) -> Group {
	let Delimiter = match Group.delimiter() {
		Pm_Delimiter::Parenthesis => Delimiter::Parenthesis,

		Pm_Delimiter::Brace => Delimiter::Brace,

		Pm_Delimiter::Bracket => Delimiter::Bracket,

		Pm_Delimiter::None => Delimiter::Parenthesis,
	};

	Group_Of(Delimiter, From_Stream(Group.stream()))
}

use proc_macro2::{
	Delimiter as Pm_Delimiter,
	Group as Pm_Group,
	Literal as Pm_Literal,
	Punct as Pm_Punct,
	Spacing as Pm_Spacing,
	Span,
	TokenStream as Stream,
	TokenTree as Pm_Tree,
};

use crate::Lexeme::Piece::Token::Delimiter::Enum as Delimiter;
use crate::Lexeme::Piece::Tree::Group::Struct as Group;
use crate::Lexeme::Piece::Convert::Group_Of::Fn as Group_Of;
use crate::Lexeme::Piece::Convert::From_Stream::Fn as From_Stream;
