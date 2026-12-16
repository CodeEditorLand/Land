//! # Lexicon::Folder::Substitute: replace template holes
//!
//! ## What this is
//!
//! Replaces `#Input` and `#Param` holes in a template with the accumulated
//! input and step arguments, optionally stamping template tokens with a span.
//!
//! ## Why it exists
//!
//! Folding and call expansion share one substitution pass; the optional stamp
//! preserves call-site spans for the proc-macro face while build-time folding
//! leaves them untouched.
//!
//! ## What it refuses
//!
//! Nothing: an unmatched `#` stays as written.

use proc_macro2::Span;

use crate::Piece::{Kind, Leaf, Piece};

/// Replace `#Input` and `#Param` holes in a template.
pub fn Fn(
	Template:&[Piece],

	Input:&[Piece],

	Argument:&[(String, Vec<Piece>)],

	Stamp:Option<Span>,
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
				Output.push(Piece::Group(crate::Piece::Group {
					Delimiter:Group.Delimiter,

					Pieces:Fn(&Group.Pieces, Input, Argument, Stamp),
				}));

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
