//! # Factory::Expand::Bind::Key: extract a Bind key
//!
//! ## Contract
//!
//! - `Fn(<Pieces>) -> Result<Option<String>, String>`: extracts the key from a
//!   whole-call `Bind("key")`, if that is the call.
//!
//! ## Limits
//!
//! - Private to `Expand::Bind`; accepts one parenthesised string literal.

/// Extract the key from a whole-call `Bind("key")`, if that is the call.
pub(super) fn Fn(Pieces: &[Piece]) -> Result<Option<String>, String> {
	let Significant: Vec<&Piece> = Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Name = match Significant.first() {
		Some(Piece::Leaf(Leaf)) if Leaf.Is_Ident() => Leaf.Text.as_str(),

		_ => return Ok(None),
	};

	if Name != "Bind" {
		return Ok(None);
	}

	let Group = match Significant.get(1) {
		Some(Piece::Group(Group))
			if matches!(Group.Delimiter, Delimiter::Parenthesis) =>
		{
			Group
		},

		_ => {
			return Err(String::from(
				"`Bind` expects one parenthesised string key",
			));
		},
	};

	let Inner: Vec<&Piece> = Group
		.Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Text = match Inner.as_slice() {
		[Piece::Leaf(Leaf)] if Leaf.Is_Literal() => Leaf.Text.as_str(),

		_ => {
			return Err(String::from("`Bind` expects one string literal key"));
		},
	};

	let Key = Text
		.strip_prefix('"')
		.and_then(|Each| Each.strip_suffix('"'))
		.ok_or_else(|| String::from("`Bind` expects a string literal key"))?;

	Ok(Some(Key.to_string()))
}

use Lexical::Lexeme::Piece::{
	LexemePiece as Piece,
	Token::Delimiter::TokenDelimiter as Delimiter,
};
