//! # Lexicon::Block: one `L!` declaration block
//!
//! ## What this is
//!
//! The declaration grammar of `L!`: the optional `local` marker and macro
//! name, then `atom Name(Params) = quote { ... };` and `shape Name(Params) =
//! quote { ... } | pipe;` items.
//!
//! ## Why it exists
//!
//! The same grammar declares the shared lexicon and each Element's local
//! lexemes. Parsing it from rowan token pieces keeps the definition language
//! independent of any Rust AST crate.
//!
//! ## What it refuses
//!
//! - A kind that is neither `atom` nor `shape`.
//! - A body that is not `quote { ... }` or a pipe.
//! - A missing `=`, `;`, or a malformed parameter list.

use syntax::SyntaxKind;

use crate::Cursor;
use crate::Piece::{Leaf, Normalize, Piece, Trim};

/// One step of a pipe: a name and its raw argument pieces.
#[derive(Debug, Clone)]
pub struct Step {
	/// The atom or shape name.
	pub Name:String,

	/// Each argument's pieces, outer trivia trimmed.
	pub Argument:Vec<Vec<Piece>>,
}

/// A template body or a pipe body.
#[derive(Debug, Clone)]
pub enum Body {
	/// A `quote { ... }` template, outer trivia trimmed.
	Template(Vec<Piece>),

	/// A `|>` / `Then` pipe of steps.
	Pipe(Vec<Step>),
}

/// One atom or shape declaration.
#[derive(Debug, Clone)]
pub struct Declaration {
	/// True for an `atom`, false for a `shape`.
	pub Is_Atom:bool,

	/// The declared name.
	pub Name:String,

	/// The declared parameter names.
	pub Parameter:Vec<String>,

	/// The declared body.
	pub Body:Body,
}

/// A whole `L!` block.
#[derive(Debug, Clone)]
pub struct Block {
	/// True for `L! { local ... }`.
	pub Local:bool,

	/// The local macro name (`local V`), when one is stated.
	pub Name:Option<String>,

	/// Every declaration in source order.
	pub Entry:Vec<Declaration>,
}

/// Parse the pieces inside one `L! { ... }` group.
pub fn Fn(Pieces:&[Piece]) -> Result<Block, String> {
	let mut Cursor = Cursor::Struct::New(Pieces);

	let mut Local = false;

	let mut Name:Option<String> = None;

	if Cursor.Peek_Ident() == Some("local") {
		Cursor.Eat_Ident("local");

		Local = true;

		if let Some(Word) = Cursor.Peek_Ident() {
			match Word == "atom" || Word == "shape" {
				true => {},

				false => {
					Name = Some(Word.to_string());

					Cursor.Next();
				},
			}
		}
	}

	let mut Entry = Vec::new();

	while !Cursor.Done() {
		Entry.push(Declaration_Fn(&mut Cursor)?);
	}

	Ok(Block { Local, Name, Entry })
}

/// Parse one `atom` or `shape` declaration.
fn Declaration_Fn(Cursor:&mut Cursor::Struct) -> Result<Declaration, String> {
	let Kind = match Cursor.Next() {
		Some(Piece::Leaf(Leaf)) if Leaf.Kind == SyntaxKind::IDENT => {
			Leaf.Text.as_str()
		},

		Some(Piece::Leaf(Leaf)) => {
			return Err(format!(
				"expected `atom` or `shape`, got `{}`",
				Leaf.Text
			));
		},

		_ => return Err(String::from("expected `atom` or `shape`")),
	};

	let Is_Atom = match Kind {
		"atom" => true,

		"shape" => false,

		Other => {
			return Err(format!(
				"expected `atom` or `shape`, got `{Other}`"
			));
		},
	};

	let Name = match Cursor.Next() {
		Some(Piece::Leaf(Leaf)) if Leaf.Kind == SyntaxKind::IDENT => {
			Leaf.Text.clone()
		},

		_ => return Err(String::from("expected a declaration name")),
	};

	let mut Parameter = Vec::new();

	if let Some(Group) = Cursor.Eat_Group() {
		match Group.Delimiter {
			crate::Piece::Delimiter::Parenthesis => {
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
				if Group.Delimiter == crate::Piece::Delimiter::Brace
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

	Ok(Declaration { Is_Atom, Name, Parameter, Body })
}

/// Parse a comma-separated parameter identifier list.
fn Parameters(Pieces:&[Piece]) -> Result<Vec<String>, String> {
	let mut Cursor = Cursor::Struct::New(Pieces);

	let mut Output = Vec::new();

	while !Cursor.Done() {
		match Cursor.Next() {
			Some(Piece::Leaf(Leaf)) if Leaf.Kind == SyntaxKind::IDENT => {
				Output.push(Leaf.Text.clone());
			},

			Some(Piece::Leaf(Leaf)) => {
				return Err(format!(
					"expected a parameter name, got `{}`",
					Leaf.Text
				));
			},

			_ => return Err(String::from("expected a parameter name")),
		}

		if !Cursor.Done() && !Cursor.Eat_Text(",") {
			return Err(String::from("expected `,` between parameters"));
		}
	}

	Ok(Output)
}

/// Parse a pipe of steps separated by `|>` or `Then`.
fn Pipe(Cursor:&mut Cursor::Struct) -> Result<Vec<Step>, String> {
	let mut Output = Vec::new();

	loop {
		let Name = match Cursor.Next() {
			Some(Piece::Leaf(Leaf)) if Leaf.Kind == SyntaxKind::IDENT => {
				Leaf.Text.clone()
			},

			_ => return Err(String::from("expected a pipe step name")),
		};

		let mut Argument = Vec::new();

		if let Some(Group) = Cursor.Eat_Group() {
			match Group.Delimiter {
				crate::Piece::Delimiter::Parenthesis => {
					Argument = Arguments(&Group.Pieces);
				},

				_ => {
					return Err(format!(
						"pipe step `{Name}` arguments must be in `( ... )`"
					));
				},
			}
		}

		Output.push(Step { Name, Argument });

		let Is_Bar = Cursor.Peek_Text("|")
			&& matches!(Cursor.Peek_N(1), Some(Piece::Leaf(Leaf)) if Leaf.Text == ">");

		if Is_Bar {
			Cursor.Eat_Text("|");

			Cursor.Eat_Text(">");
		} else if Cursor.Eat_Ident("Then") {
		} else {
			break;
		}
	}

	Ok(Output)
}

/// Split a parenthesised argument list on top-level commas.
pub fn Arguments(Pieces:&[Piece]) -> Vec<Vec<Piece>> {
	let mut Output = Vec::new();

	let mut Current = Vec::new();

	for Each in Pieces {
		match Each {
			Piece::Leaf(Leaf) if Leaf.Text == "," && Leaf.Kind != SyntaxKind::IDENT => {
				Output.push(Normalize(&Current));

				Current = Vec::new();
			},

			Other => Current.push(Other.clone()),
		}
	}

	let Last = Normalize(&Current);

	match Last.is_empty() && Output.is_empty() {
		true => {},

		false => Output.push(Last),
	}

	Output
}
