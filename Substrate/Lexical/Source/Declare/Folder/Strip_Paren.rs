//! # Lexical::Declare::Folder::Strip_Paren: drop one redundant outer paren pair
//!
//! ## Contract
//!
//! - `Fn` MUST return trimmed input and unwrap one outer `( ... )` group.
//! - Input without one outer parenthesised group MUST be returned trimmed.
//!
//! ## Limits
//!
//! - Keeps emitted expressions from growing redundant parentheses.
//! - One pair only.

use crate::Lexeme::Piece::Token::Delimiter::Enum as Delimiter;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Lexeme::Piece::Text::Trim::Fn as Trim;

/// Drop one redundant outer parenthesis pair around an accumulated input.
pub fn Fn(Input:&[Piece]) -> Vec<Piece> {
	let Trimmed = Trim(Input);

	if Trimmed.len() == 1 {
		if let Piece::Group(Group) = &Trimmed[0] {
			if Group.Delimiter == Delimiter::Parenthesis {
				return Group.Pieces.clone();
			}
		}
	}

	Trimmed
}
