//! # Lexical::Test::Piece: token-tree conversion, trivia and rendering helpers
//!
//! ## Contract
//!
//! - `From_Stream`/`To_Stream` MUST round-trip proc-macro token trees and keep
//!   all three group delimiters.
//! - `Trim`/`Normalize` MUST drop outer trivia and collapse internal whitespace
//!   only where two adjacent pieces need a space.
//! - `Is_Punct`/`Neutralize`/`Leaf` constructors MUST agree on kinds and text.
//!
//! ## Limits
//!
//! - Fixed token samples only; no exhaustive Unicode or raw-ident coverage.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use proc_macro2::{Span, TokenStream, TokenTree};

use Lexical::{
	Piece::{
		Delimiter,
		From_Group,
		From_Stream,
		Group_Of,
		Is_Punct,
		Kind,
		Leaf,
		Neutralize,
		Normalize,
		Piece,
		To_Stream,
		Trim,
	},
	Render,
};

fn Word(Text:&str) -> Piece { Piece::Leaf(Leaf::Ident(Text)) }

fn Punct(Text:&str) -> Piece { Piece::Leaf(Leaf::Punct(Text)) }

fn Space() -> Piece {

	Piece::Leaf(Leaf {
		Joint:false,

		Kind:Kind::Trivia,

		Span:Span::call_site(),

		Text:String::from(" "),
	})
}

#[test]
fn Stream_Round_Trips_And_Keeps_All_Delimiters() {

	let Source = "foo(bar, 1) + [x] { y }";

	let Stream:TokenStream = Source.parse().expect("source lexes");

	let Pieces = From_Stream(Stream.clone());

	assert_eq!(Pieces.len(), 5);

	assert_eq!(To_Stream(&Pieces).to_string(), Stream.to_string());

	let Delimiters:Vec<Delimiter> = Pieces
		.iter()
		.filter_map(|Each| {
			match Each {
				Piece::Group(Group) => Some(Group.Delimiter),

				_ => None,
			}
		})
		.collect();

	assert_eq!(
		Delimiters,

		vec![Delimiter::Parenthesis, Delimiter::Bracket, Delimiter::Brace]
	);

	assert_eq!(Delimiter::Parenthesis.Open(), "(");

	assert_eq!(Delimiter::Parenthesis.Close(), ")");

	assert_eq!(Delimiter::Brace.Open(), "{");

	assert_eq!(Delimiter::Brace.Close(), "}");

	assert_eq!(Delimiter::Bracket.Open(), "[");

	assert_eq!(Delimiter::Bracket.Close(), "]");
}

#[test]
fn From_Group_Preserves_Delimiter_And_Children() {

	let Stream:TokenStream = "(x)".parse().expect("lexes");

	let Some(TokenTree::Group(Group)) = Stream.into_iter().next() else {
		panic!("expected one group");
	};

	let Converted = From_Group(&Group);

	assert_eq!(Converted.Delimiter, Delimiter::Parenthesis);

	assert_eq!(Render::Text(&Converted.Pieces), "x");

	let Built = Group_Of(Delimiter::Bracket, vec![Word("y")]);

	assert_eq!(Built.Delimiter, Delimiter::Bracket);

	assert_eq!(Render::Text(&Built.Pieces), "y");
}

#[test]
fn Leaf_Constructors_Set_Kinds_And_Predicates() {

	let Punct = Leaf::Punct("=>");

	assert_eq!(Punct.Kind, Kind::Punct);

	assert_eq!(Punct.Text, "=>");

	assert!(!Punct.Joint);

	assert!(!Punct.Trivia());

	assert!(!Punct.Is_Ident());

	assert!(!Punct.Is_Literal());

	let Ident = Leaf::Ident("name");

	assert_eq!(Ident.Kind, Kind::Ident);

	assert!(Ident.Is_Ident());

	assert!(!Ident.Is_Literal());

	let Underscore = Leaf {
		Joint:false,

		Kind:Kind::Punct,

		Span:Span::call_site(),

		Text:String::from("_"),
	};

	assert!(Underscore.Is_Ident());

	let Literal = Leaf {
		Joint:false,

		Kind:Kind::Literal,

		Span:Span::call_site(),

		Text:String::from("1u8"),
	};

	assert!(Literal.Is_Literal());

	let Trivia = Space();

	assert!(Trivia_Leaf_Is_Trivia(&Trivia));
}

fn Trivia_Leaf_Is_Trivia(Each:&Piece) -> bool {

	match Each {
		Piece::Leaf(Leaf) => Leaf.Trivia(),

		_ => false,
	}
}

#[test]
fn Trim_And_Normalize_Collapse_Only_Where_Needed() {

	let Pieces = vec![Space(), Word("a"), Space(), Space(), Word("b"), Space()];

	assert_eq!(Trim(&Pieces).len(), 4);

	let Normal = Normalize(&Pieces);

	assert_eq!(Render::Text(&Normal), "a b");

	let Dotted = vec![Word("foo"), Space(), Punct("."), Space(), Word("bar")];

	assert_eq!(Render::Text(&Normalize(&Dotted)), "foo.bar");

	let Call = vec![
		Word("if"),

		Space(),

		Piece::Group(Group_Of(Delimiter::Parenthesis, vec![Word("x")])),
	];

	assert_eq!(Render::Text(&Normalize(&Call)), "if (x)");

	let Bang = vec![
		Punct("!"),

		Space(),

		Piece::Group(Group_Of(Delimiter::Parenthesis, vec![Word("x")])),
	];

	assert_eq!(Render::Text(&Normalize(&Bang)), "!(x)");

	let Nested = vec![Piece::Group(Group_Of(
		Delimiter::Parenthesis,

		vec![Word("a"), Space(), Word("b")],
	))];

	assert_eq!(Render::Text(&Normalize(&Nested)), "(a b)");
}

#[test]
fn Is_Punct_Requires_A_Non_Ident_Leaf() {

	assert!(Is_Punct(&Punct("="), "="));

	assert!(!Is_Punct(&Word("="), "="));

	assert!(!Is_Punct(
		&Piece::Group(Group_Of(Delimiter::Parenthesis, Vec::new())),

		"="
	));
}

#[test]
fn Neutralize_Preserves_Structure_And_Text() {

	let Stream:TokenStream = "foo(bar, [baz])".parse().expect("lexes");

	let Pieces = From_Stream(Stream.clone());

	let Neutral = Neutralize(&Pieces);

	assert_eq!(To_Stream(&Neutral).to_string(), Stream.to_string());

	assert_eq!(Render::Text(&Neutral), Render::Text(&Pieces));
}
