//! # Lexical::Test::Block::Cursor_Skips_Trivia_On_Every_Look_And_Step: cursor skips trivia on every look and step

#[test]
fn Fn() {
	let Trivia = || {
		Piece::Leaf(Leaf {
			Joint: false,

			Kind: Kind::Trivia,

			Span: Span::call_site(),

			Text: String::from("  "),
		})
	};

	let Pieces = vec![
		Trivia(),
		Piece::Leaf(Leaf::Ident("atom")),
		Trivia(),
		Piece::Leaf(Leaf::Punct("(")),
		Piece::Group(Group_Of(
			Delimiter::Parenthesis,
			vec![Piece::Leaf(Leaf::Ident("x"))],
		)),
		Piece::Leaf(Leaf::Ident("tail")),
	];

	let mut Cursor = Cursor::DeclareCursor::New(&Pieces);

	assert_eq!(Cursor.Peek_Ident(), Some("atom"));

	assert!(matches!(
		Cursor.Peek_N(0),

		Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Ident && Leaf.Text == "atom"
	));

	assert!(matches!(
		Cursor.Peek_N(1),

		Some(Piece::Leaf(Leaf)) if Leaf.Kind == Kind::Punct && Leaf.Text == "("
	));

	assert!(matches!(Cursor.Peek_N(2), Some(Piece::Group(_))));

	assert!(Cursor.Peek_N(9).is_none());

	assert!(Cursor.Eat_Ident("atom"));

	assert!(!Cursor.Eat_Ident("atom"));

	assert!(Cursor.Peek_Text("("));

	assert!(Cursor.Eat_Text("("));

	let Group = Cursor.Eat_Group().expect("group");

	assert_eq!(Group.Delimiter, Delimiter::Parenthesis);

	assert_eq!(Render::Text::Fn(&Group.Pieces), "x");

	assert!(Cursor.Eat_Text("tail"));

	assert!(Cursor.Done());

	let Only = [Trivia()];

	let mut Only_Trivia = Cursor::DeclareCursor::New(&Only);

	assert!(Only_Trivia.Done());

	let mut Empty = Cursor::DeclareCursor::New(&[]);

	assert!(Empty.Peek().is_none());

	assert!(Empty.Next().is_none());
}

use proc_macro2::{Span, TokenStream};
use Lexical::{
	Declare::{
		Block as Block_Module,
		Block::{Argument, Body::BlockBodyEnumType as Body},
		Cursor,
	},
	Lexeme::{
		Piece::{
			Convert::{
				From_Stream::Fn as From_Stream,
				Group_Of::Fn as Group_Of,
			},
			LexemePiece as Piece,
			Token::{
				Delimiter::TokenDelimiter as Delimiter,
				Kind::TokenKindEnum as Kind,
				Leaf::TokenLeaf as Leaf,
			},
		},
		Render,
	},
};

use crate::Support::{GroupPieces::Fn as Group_Pieces, Pieces::Fn as Pieces};
