//! # Test: the connective graph vocabulary
//!
//! ## Contract
//!
//! - `Node::Parse` MUST refuse names that fail `Node::Check`: empty, key
//!   delimiters (`:`/`|`) and control characters (tab/newline/CR).
//! - A parsed node MUST round-trip through `Key`.
//! - `Connection::Parse` MUST refuse extra fields and malformed endpoints.
//!
//! ## Limits
//!
//! - Pure parsing only; no graph folding or I/O.

use crate::Graph::{Connection, Edge, Node};

#[test]
fn parse_accepts_valid_key_and_round_trips() {

	let Parsed = Node::Parse("material:surface").expect("a valid node parses");

	assert_eq!(Parsed, Node::Material(String::from("surface")));

	assert_eq!(Parsed.Key(), "material:surface");

	assert_eq!(Node::Parse(&Parsed.Key()), Some(Parsed));
}

#[test]
fn parse_refuses_empty_and_unknown_kind() {

	assert_eq!(Node::Parse("material:"), None);

	assert_eq!(Node::Parse("material"), None);

	assert_eq!(Node::Parse("unknown:surface"), None);
}

#[test]
fn parse_refuses_key_delimiters() {

	assert_eq!(
		Node::Parse("material:a:b"),

		None,

		"a second colon in the name is refused"
	);

	assert_eq!(
		Node::Parse("material:a|b"),

		None,

		"a pipe in the name is refused"
	);

	assert_eq!(Node::Parse("material:|"), None, "a bare pipe name is refused");
}

#[test]
fn parse_refuses_control_characters() {

	for Name in ["a\tb", "a\nb", "a\rb"] {
		assert_eq!(
			Node::Parse(&format!("material:{Name}")),

			None,

			"control characters in `{Name:?}` are refused"
		);
	}
}

#[test]
fn connection_parse_refuses_extra_and_malformed_parts() {

	let Valid = Connection::New(
		Node::Material(String::from("a")),

		Edge::Uses,

		Node::Provider(String::from("b")),
	);

	let Text = Valid.Key();

	assert_eq!(Connection::Parse(&Text), Some(Valid));

	assert_eq!(Connection::Parse(&format!("{Text}|extra")), None);

	assert_eq!(Connection::Parse("material:a|unknown|provider:b"), None);

	assert_eq!(Connection::Parse("material:a|uses|provider:a:b"), None);
}
