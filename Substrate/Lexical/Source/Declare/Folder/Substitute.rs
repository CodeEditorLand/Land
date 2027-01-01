//! # Lexical::Declare::Folder::Substitute: replace template holes
//!
//! ## Contract
//!
//! - `Substitute` MUST replace `#Input` and `#Param` holes with accumulated
//!   input and step arguments, optionally stamping spans.
//! - An unmatched `#` MUST stay as written.
//!
//! ## Limits
//!
//! - One pass shared by folding and call expansion.
//! - Proc-macro face stamps call-site spans; build-time folding leaves them
//!   untouched.

/// Replace `#Input` and `#Param` holes in a template.
pub fn Fn(
	Template: &[Piece],

	Input: &[Piece],

	Argument: &[(String, Vec<Piece>)],

	Stamp: Option<Span>,
) -> Vec<Piece> {
	let mut Output = Vec::new();

	let mut Index = 0usize;

	while Index < Template.len() {
		match &Template[Index] {
			Piece::Leaf(Leaf) if Leaf.Text == "#" => {
				let mut Next = Index + 1;

				loop {
					match Template.get(Next) {
						Some(Piece::Leaf(Leaf)) if Leaf.Trivia() => {
							Next += 1;
						},

						_ => break,
					}
				}

				if let Some(Piece::Leaf(Leaf)) = Template.get(Next) {
					if Leaf.Kind == Kind::Ident {
						let Name = Leaf.Text.as_str();

						if Name == "Input" {
							Output.extend(Input.iter().cloned());

							Index = Next + 1;

							continue;
						}

						if let Some((_, Replacement)) =
							Argument.iter().find(|(Each, _)| Each == Name)
						{
							Output.extend(Replacement.iter().cloned());

							Index = Next + 1;

							continue;
						}
					}
				}

				let mut Token = Template[Index].clone();

				if let (Some(Span), Piece::Leaf(Leaf)) = (Stamp, &mut Token) {
					Leaf.Span = Span;
				}

				Output.push(Token);

				Index += 1;
			},

			Piece::Group(Group) => {
				Output.push(Piece::Group(
					crate::Lexeme::Piece::Tree::Group::TreeGroup {
						Delimiter: Group.Delimiter,

						Pieces: Fn(&Group.Pieces, Input, Argument, Stamp),
					},
				));

				Index += 1;
			},

			Other => {
				let mut Token = Other.clone();

				if let (Some(Span), Piece::Leaf(Leaf)) = (Stamp, &mut Token) {
					Leaf.Span = Span;
				}

				Output.push(Token);

				Index += 1;
			},
		}
	}

	Output
}

use proc_macro2::Span;

use crate::Lexeme::Piece::{
	LexemePiece as Piece,
	Token::Kind::TokenKindEnum as Kind,
};
