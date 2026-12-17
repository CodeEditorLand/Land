//! # Lexicon::Piece: an owned token tree
//!
//! ## What this is
//!
//! The token tree a lexeme is written in: leaves carry a neutral `Kind`, the
//! exact spelling, a span and punctuation jointness; groups carry their
//! delimiter and children. Pieces come from `proc_macro2::TokenTree`, so the
//! same representation serves both the in-memory macro face and build-time
//! expansion.
//!
//! ## Why it exists
//!
//! The definition language and the call language are both token languages:
//! `#Input.get(#Key)` is a template, `Value |> Key(Key)` is a pipe. A small
//! owned tree lets substitution, folding and rendering work without depending
//! on a particular Rust parser or syntax tree.
//!
//! ## What it refuses
//!
//! - A guessed delimiter: only `(`, `{` and `[` open a group.
//! - A non-token input: the lexer reports the failure before pieces exist.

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

/// The neutral kind of one leaf token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
	/// An identifier or keyword.
	Ident,

	/// Punctuation.
	Punct,

	/// A literal (string, number, char, byte string, ...).
	Literal,

	/// Trivia, when a source adapter supplies it.
	Trivia,

	/// Any other leaf.
	Other,
}

/// One delimiter pair around a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delimiter {
	/// `( ... )`.
	Parenthesis,

	/// `{ ... }`.
	Brace,

	/// `[ ... ]`.
	Bracket,
}

impl Delimiter {
	/// The opening spelling.
	pub fn Open(self) -> &'static str {
		match self {
			Delimiter::Parenthesis => "(",

			Delimiter::Brace => "{",

			Delimiter::Bracket => "[",
		}
	}

	/// The closing spelling.
	pub fn Close(self) -> &'static str {
		match self {
			Delimiter::Parenthesis => ")",

			Delimiter::Brace => "}",

			Delimiter::Bracket => "]",
		}
	}
}

/// One leaf token with its kind, exact text, span and jointness.
#[derive(Debug, Clone)]
pub struct Leaf {
	/// The neutral token kind.
	pub Kind:Kind,

	/// The exact source spelling.
	pub Text:String,

	/// The span the token came from (call site for template tokens).
	pub Span:Span,

	/// Whether a punctuation leaf is joint with the next token.
	pub Joint:bool,
}

impl Leaf {
	/// Whether the leaf is whitespace or a comment.
	pub fn Trivia(&self) -> bool { self.Kind == Kind::Trivia }

	/// Build a synthetic punctuation leaf.
	pub fn Punct(Text:&str) -> Self {
		Self {
			Kind:Kind::Punct,

			Text:Text.to_string(),

			Span:Span::call_site(),

			Joint:false,
		}
	}

	/// Build a synthetic identifier leaf.
	pub fn Ident(Text:&str) -> Self {
		Self {
			Kind:Kind::Ident,

			Text:Text.to_string(),

			Span:Span::call_site(),

			Joint:false,
		}
	}

	/// Build a leaf from a proc-macro identifier token.
	pub fn Token_Ident(Text:String, Span:Span) -> Self {
		Self { Kind:Kind::Ident, Text, Span, Joint:false }
	}

	/// Build a leaf from a proc-macro punctuation token.
	pub fn Token_Punct(Text:String, Span:Span, Joint:bool) -> Self {
		Self { Kind:Kind::Punct, Text, Span, Joint }
	}

	/// Build a leaf from a proc-macro literal token.
	pub fn Token_Literal(Text:String, Span:Span) -> Self {
		Self { Kind:Kind::Literal, Text, Span, Joint:false }
	}

	/// Whether the leaf spells an identifier or keyword.
	pub fn Is_Ident(&self) -> bool {
		self.Kind == Kind::Ident || self.Text == "_"
	}

	/// Whether the leaf spells a literal.
	pub fn Is_Literal(&self) -> bool { self.Kind == Kind::Literal }
}

/// A delimited group of pieces.
#[derive(Debug, Clone)]
pub struct Group {
	/// The delimiter pair.
	pub Delimiter:Delimiter,

	/// The pieces inside the delimiters.
	pub Pieces:Vec<Piece>,
}

/// One node of a token tree.
#[derive(Debug, Clone)]
pub enum Piece {
	/// A leaf token.
	Leaf(Leaf),

	/// A delimited group.
	Group(Group),
}

/// Convert one proc-macro group into a Lexicon group.
pub fn From_Group(Group:&Pm_Group) -> Group {
	let Delimiter = match Group.delimiter() {
		Pm_Delimiter::Parenthesis => Delimiter::Parenthesis,

		Pm_Delimiter::Brace => Delimiter::Brace,

		Pm_Delimiter::Bracket => Delimiter::Bracket,

		Pm_Delimiter::None => Delimiter::Parenthesis,
	};

	Group_Of(Delimiter, From_Stream(Group.stream()))
}

/// Build a group from a delimiter and pieces.
pub fn Group_Of(Delimiter:Delimiter, Pieces:Vec<Piece>) -> Group {
	Group { Delimiter, Pieces }
}

/// Convert a proc-macro token stream into Lexicon pieces.
pub fn From_Stream(Stream:Stream) -> Vec<Piece> {
	let mut Output = Vec::new();

	for Token in Stream {
		match Token {
			Pm_Tree::Group(Group) => {
				Output.push(Piece::Group(From_Group(&Group)));
			},

			Pm_Tree::Ident(Ident) => {
				Output.push(Piece::Leaf(Leaf::Token_Ident(
					Ident.to_string(),
					Ident.span(),
				)));
			},

			Pm_Tree::Punct(Punct) => {
				Output.push(Piece::Leaf(Leaf::Token_Punct(
					Punct.as_char().to_string(),
					Punct.span(),
					Punct.spacing() == Pm_Spacing::Joint,
				)));
			},

			Pm_Tree::Literal(Literal) => {
				Output.push(Piece::Leaf(Leaf::Token_Literal(
					Literal.to_string(),
					Literal.span(),
				)));
			},
		}
	}

	Output
}

/// Convert Lexicon pieces back into a proc-macro token stream.
pub fn To_Stream(Pieces:&[Piece]) -> Stream {
	let mut Output = Stream::new();

	for (Index, Each) in Pieces.iter().enumerate() {
		match Each {
			Piece::Group(Group) => {
				let Delimiter = match Group.Delimiter {
					Delimiter::Parenthesis => Pm_Delimiter::Parenthesis,

					Delimiter::Brace => Pm_Delimiter::Brace,

					Delimiter::Bracket => Pm_Delimiter::Bracket,
				};

				Output.extend(Some(Pm_Tree::Group(Pm_Group::new(
					Delimiter,
					To_Stream(&Group.Pieces),
				))));
			},

			Piece::Leaf(Leaf) => {
				if Leaf.Trivia() {
					continue;
				}

				if Leaf.Is_Ident() {
					Output.extend(Some(Pm_Tree::Ident(
						proc_macro2::Ident::new(&Leaf.Text, Leaf.Span),
					)));

					continue;
				}

				if Leaf.Is_Literal() {
					match Leaf.Text.parse::<Pm_Literal>() {
						Ok(mut Literal) => {
							Literal.set_span(Leaf.Span);

							Output.extend(Some(Pm_Tree::Literal(Literal)));
						},

						Err(_) => {
							Output.extend(Some(Pm_Tree::Ident(
								proc_macro2::Ident::new(&Leaf.Text, Leaf.Span),
							)));
						},
					}

					continue;
				}

				let Chars:Vec<char> = Leaf.Text.chars().collect();

				for (At, Char) in Chars.iter().enumerate() {
					let Next_Punct =
						match Chars.len() > 1 && At + 1 < Chars.len() {
							true => true,

							false => Next_Is_Punct(Pieces, Index + 1),
						};

					let Spacing = match Next_Punct || Leaf.Joint {
						true => Pm_Spacing::Joint,

						false => Pm_Spacing::Alone,
					};

					let mut Punct = Pm_Punct::new(*Char, Spacing);

					Punct.set_span(Leaf.Span);

					Output.extend(Some(Pm_Tree::Punct(Punct)));
				}
			},
		}
	}

	Output
}

/// Whether the next non-trivia piece is punctuation.
fn Next_Is_Punct(Pieces:&[Piece], Start:usize) -> bool {
	let mut Index = Start;

	while Index < Pieces.len() {
		match &Pieces[Index] {
			Piece::Leaf(Leaf) if Leaf.Trivia() => {
				Index += 1;
			},

			Piece::Leaf(Leaf) => {
				return !Leaf.Is_Ident() && !Leaf.Is_Literal();
			},

			Piece::Group(_) => return false,
		}
	}

	false
}

/// Drop leading and trailing trivia from a piece slice.
pub fn Trim(Pieces:&[Piece]) -> Vec<Piece> {
	let mut Start = 0usize;

	let mut End = Pieces.len();

	while Start < End {
		match &Pieces[Start] {
			Piece::Leaf(Each) if Each.Trivia() => Start += 1,

			_ => break,
		}
	}

	while End > Start {
		match &Pieces[End - 1] {
			Piece::Leaf(Each) if Each.Trivia() => End -= 1,

			_ => break,
		}
	}

	Pieces[Start..End].to_vec()
}

/// Normalise a piece slice, recursively normalising groups.
///
/// Source adapters that supply trivia use this to collapse whitespace runs;
/// the proc-macro token stream already has no trivia, so this is mostly a
/// recursive copy.
pub fn Normalize(Pieces:&[Piece]) -> Vec<Piece> {
	let mut Output:Vec<Piece> = Vec::new();

	let mut Pending = false;

	for Each in Pieces {
		match Each {
			Piece::Leaf(Leaf) if Leaf.Trivia() => {
				Pending = true;
			},

			Piece::Leaf(Leaf) => {
				let Current = Piece::Leaf(Leaf.clone());

				if Pending {
					if let Some(Last) = Output.last() {
						if Needs_Space(Last, &Current) {
							Output.push(Piece::Leaf(Leaf {
								Kind:Kind::Trivia,

								Text:String::from(" "),

								Span:Span::call_site(),

								Joint:false,
							}));
						}
					}
				}

				Pending = false;

				Output.push(Current);
			},

			Piece::Group(Group) => {
				let Current = Piece::Group(Group {
					Delimiter:Group.Delimiter,

					Pieces:Normalize(&Group.Pieces),
				});

				if Pending {
					if let Some(Last) = Output.last() {
						if Needs_Space(Last, &Current) {
							Output.push(Piece::Leaf(Leaf {
								Kind:Kind::Trivia,

								Text:String::from(" "),

								Span:Span::call_site(),

								Joint:false,
							}));
						}
					}
				}

				Pending = false;

				Output.push(Current);
			},
		}
	}

	Output
}

/// Whether two adjacent pieces need a space between them.
fn Needs_Space(Prev:&Piece, Next:&Piece) -> bool {
	if let Piece::Leaf(Leaf) = Prev {
		if matches!(
			Leaf.Text.as_str(),
			"(" | "[" | "{" | "." | "#" | "&" | "!" | "@"
		) {
			return false;
		}
	}

	if let Piece::Leaf(Leaf) = Next {
		if matches!(
			Leaf.Text.as_str(),
			"." | "," | ";" | ":" | ")" | "]" | "}" | "?" | "!"
		) {
			return false;
		}
	}

	true
}

/// Whether a piece is a punctuation leaf with this spelling.
pub fn Is_Punct(Piece:&Piece, Text:&str) -> bool {
	match Piece {
		Piece::Leaf(Leaf) => Leaf.Kind != Kind::Ident && Leaf.Text == Text,

		_ => false,
	}
}

/// Return a copy of the pieces with every leaf span replaced by the call
/// site. A table cached across proc-macro invocations must not hold spans
/// from an earlier invocation; call-site spans are valid everywhere.
pub fn Neutralize(Pieces:&[Piece]) -> Vec<Piece> {
	Pieces
		.iter()
		.map(|Each| {
			match Each {
				Piece::Leaf(Leaf) => {
					Piece::Leaf(Leaf {
						Span:Span::call_site(),
						..Leaf.clone()
					})
				},

				Piece::Group(Group) => {
					Piece::Group(Group {
						Delimiter:Group.Delimiter,
						Pieces:Neutralize(&Group.Pieces),
					})
				},
			}
		})
		.collect()
}
