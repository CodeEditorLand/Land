//! # Lexical::Declare::Block::Declaration_Fn: Declaration_Fn

use crate::Declare::Block::Body::Enum as Body;
use crate::Declare::Block::Declaration::Struct as Declaration;
use crate::Declare::Block::Parameters::Fn as Parameters;
use crate::Declare::Block::Pipe::Fn as Pipe;
use crate::Lexeme::Piece::Token::Kind::Enum as Kind;
use crate::Lexeme::Piece::Text::Normalize::Fn as Normalize;
use crate::Lexeme::Piece::Enum as Piece;
use crate::Declare::Cursor as Cursor;

/// Parse one `atom` or `shape` declaration.
pub(in crate::Declare::Block) fn Fn(Cursor:&mut Cursor::Struct) -> Result<Declaration, String> {
	let Is_Atom = match match Cursor.Next() {
		Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident => {
			Leaf.Text.as_str()
		},

		Some(Piece::Leaf(Leaf)) => {
			return Err(format!(
				"expected `atom` or `shape`, got `{}`",
				Leaf.Text
			));
		},

		_ => return Err(String::from("expected `atom` or `shape`")),
	} {
		"atom" => true,

		"shape" => false,

		Other => {
			return Err(format!("expected `atom` or `shape`, got `{Other}`"));
		},
	};

	let Name = match Cursor.Next() {
		Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident => {
			Leaf.Text.clone()
		},

		_ => return Err(String::from("expected a declaration name")),
	};

	let mut Parameter = Vec::new();

	if let Some(Group) = Cursor.Eat_Group() {
		match Group.Delimiter {
			crate::Lexeme::Piece::Token::Delimiter::Enum::Parenthesis => {
				Parameter = Parameters(&Group.Pieces)?;
			},

			_ => {
				return Err(format!(
					"declaration `{Name}` parameters must be in `( ... )`"
				));
			},
		}
	}

	if !Cursor.Eat_Text("=") {
		return Err(format!("expected `=` after `{Name}`"));
	}

	let Body = if Cursor.Peek_Ident() == Some("quote")
		&& matches!(
			Cursor.Peek_N(1),

			Some(Piece::Group(Group))
				if Group.Delimiter == crate::Lexeme::Piece::Token::Delimiter::Enum::Brace
		) {
		Cursor.Eat_Ident("quote");

		match Cursor.Eat_Group() {
			Some(Group) => Body::Template(Normalize(&Group.Pieces)),

			None => {
				return Err(format!("expected `{{ ... }}` after `quote`"));
			},
		}
	} else {
		Body::Pipe(Pipe(Cursor)?)
	};

	if !Cursor.Eat_Text(";") {
		return Err(format!("expected `;` after `{Name}`"));
	}

	Ok(Declaration { Body, Is_Atom, Name, Parameter })
}
