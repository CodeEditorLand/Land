//! # Factory::Declaration::Parse: parse one declaration body
//!
//! ## Contract
//!
//! - `Fn(<Pieces>) -> Result<Declaration::FactoryDeclaration, String>`: parses
//!   one `Kind Name { Field: value, ... }` body.
//! - A block not `Kind Name { ... }` MUST be refused with the expected shape.
//!
//! ## Limits
//!
//! - Delegates field parsing to `ParseFields::Fn`.

/// Parse one `Kind Name { Field: value, ... }` body.
pub fn Fn(Pieces: &[Piece]) -> Result<super::FactoryDeclaration, String> {
	let Significant: Vec<&Piece> = Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Kind = match Significant.first() {
		Some(Piece::Leaf(Leaf)) if Leaf.Is_Ident() => Leaf.Text.clone(),

		_ => {
			return Err(String::from(
				"declaration must start with `Kind Name { ... }`",
			));
		},
	};

	let Name = match Significant.get(1) {
		Some(Piece::Leaf(Leaf)) if Leaf.Is_Ident() => Leaf.Text.clone(),

		_ => {
			return Err(String::from(
				"declaration must start with `Kind Name { ... }`",
			));
		},
	};

	let Group = match Significant.get(2) {
		Some(Piece::Group(Group)) => Group,

		_ => {
			return Err(format!(
				"declaration `{Kind} {Name}` needs a `{{ ... }}` body"
			));
		},
	};

	Ok(super::New(Kind, Name, super::ParseFields::Fn(&Group.Pieces)?))
}

use Lexical::Lexeme::Piece::LexemePiece as Piece;
