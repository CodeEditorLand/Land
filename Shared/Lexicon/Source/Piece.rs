//! # Lexicon::Piece: a lossless token tree
//!
//! ## What this is
//!
//! The token tree a lexeme is written in: leaves carry the rowan
//! `SyntaxKind` and the exact source text, groups carry their delimiter and
//! children. Trivia (whitespace and comments) are leaves like any other, so a
//! template rendered back to text keeps the author's layout.
//!
//! ## Why it exists
//!
//! The definition language and the call language are both token languages:
//! `#Input.get(#Key)` is a template, `Value |> Key(Key)` is a pipe. A small
//! owned tree read from the rowan CST is what lets substitution and rendering
//! work without re-parsing text.
//!
//! ## What it refuses
//!
//! - A node that is not a `TOKEN_TREE`: `From_Node` returns `None`.
//! - A guessed delimiter: only `(`, `{` and `[` open a group.

use proc_macro2::Span;
use syntax::{NodeOrToken, SyntaxKind, SyntaxNode};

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
	/// The rowan token kind (or the synthetic kind from a proc-macro token).
	pub Kind:SyntaxKind,

	/// The exact source spelling.
	pub Text:String,

	/// The span the token came from (call site for template tokens).
	pub Span:Span,

	/// Whether a punctuation leaf is joint with the next token.
	pub Joint:bool,
}

impl Leaf {
	/// Whether the leaf is whitespace or a comment.
	pub fn Trivia(&self) -> bool {
		matches!(self.Kind, SyntaxKind::WHITESPACE | SyntaxKind::COMMENT)
	}

	/// Build a synthetic punctuation leaf.
	pub fn Punct(Text:&str) -> Self {
		Self {
			Kind:SyntaxKind::POUND,
			Text:Text.to_string(),
			Span:Span::call_site(),
			Joint:false,
		}
	}

	/// Build a synthetic identifier leaf.
	pub fn Ident(Text:&str) -> Self {
		Self {
			Kind:SyntaxKind::IDENT,
			Text:Text.to_string(),
			Span:Span::call_site(),
			Joint:false,
		}
	}

	/// Build a leaf from a proc-macro identifier token.
	pub fn Token_Ident(Text:String, Span:Span) -> Self {
		Self { Kind:SyntaxKind::IDENT, Text, Span, Joint:false }
	}

	/// Build a leaf from a proc-macro punctuation token.
	pub fn Token_Punct(Text:String, Span:Span, Joint:bool) -> Self {
		Self { Kind:SyntaxKind::POUND, Text, Span, Joint }
	}

	/// Build a leaf from a proc-macro literal token.
	pub fn Token_Literal(Text:String, Span:Span) -> Self {
		Self { Kind:SyntaxKind::STRING, Text, Span, Joint:false }
	}

	/// Whether the leaf spells an identifier or keyword.
	pub fn Is_Ident(&self) -> bool {
		self.Kind == SyntaxKind::IDENT || self.Kind.is_any_identifier() || self.Text == "_"
	}

	/// Whether the leaf spells a literal.
	pub fn Is_Literal(&self) -> bool {
		matches!(
			self.Kind,
			SyntaxKind::STRING
				| SyntaxKind::INT_NUMBER
				| SyntaxKind::FLOAT_NUMBER
				| SyntaxKind::CHAR
				| SyntaxKind::BYTE
				| SyntaxKind::BYTE_STRING
				| SyntaxKind::C_STRING
		)
	}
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

/// Read a rowan `TOKEN_TREE` node into a group.
pub fn From_Node(Node:&SyntaxNode) -> Option<Group> {
	if Node.kind() != SyntaxKind::TOKEN_TREE {
		return None;
	}

	let All:Vec<_> = Node.children_with_tokens().collect();

	let First = All.first()?;

	let Last = All.last()?;

	let Delimiter = match First.kind() {
		SyntaxKind::L_PAREN => Delimiter::Parenthesis,

		SyntaxKind::L_CURLY => Delimiter::Brace,

		SyntaxKind::L_BRACK => Delimiter::Bracket,

		_ => return None,
	};

	let _ = Last;

	let mut Pieces = Vec::new();

	for Child in All.iter().skip(1).take(All.len().saturating_sub(2)) {
		match Child {
			NodeOrToken::Node(Nested) => {
				match From_Node(Nested) {
					Some(Inner) => Pieces.push(Piece::Group(Inner)),

					None => {},
				}
			},

			NodeOrToken::Token(Token) => {
				Pieces.push(Piece::Leaf(Leaf {
					Kind:Token.kind(),

					Text:Token.text().to_string(),

					Span:Span::call_site(),

					Joint:false,
				}));
			},
		}
	}

	Some(Group { Delimiter, Pieces })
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

/// Collapse trivia runs to the single space the tokens need.
///
/// Templates are written with indentation for the definition file; when a
/// template is expanded into a call site its newlines and tabs would carry
/// that unrelated indentation with it. Normalisation drops leading/trailing
/// trivia and writes one space between tokens that need separation, none
/// before `.`, `,`, `;` and friends.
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

				if Pending && !Output.is_empty() {
					let Last = Output.last().unwrap();

					if Needs_Space(Last, &Current) {
						Output.push(Piece::Leaf(Leaf {
							Kind:SyntaxKind::WHITESPACE,

							Text:String::from(" "),

							Span:Span::call_site(),

							Joint:false,
						}));
					}
				}

				Pending = false;

				Output.push(Current);
			},

			Piece::Group(Group) => {
				let Current = Piece::Group(crate::Piece::Group {
					Delimiter:Group.Delimiter,

					Pieces:Normalize(&Group.Pieces),
				});

				if Pending && !Output.is_empty() {
					let Last = Output.last().unwrap();

					if Needs_Space(Last, &Current) {
						Output.push(Piece::Leaf(Leaf {
							Kind:SyntaxKind::WHITESPACE,

							Text:String::from(" "),

							Span:Span::call_site(),

							Joint:false,
						}));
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
		Piece::Leaf(Leaf) => {
			Leaf.Kind != SyntaxKind::IDENT && Leaf.Text == Text
		},

		_ => false,
	}
}
