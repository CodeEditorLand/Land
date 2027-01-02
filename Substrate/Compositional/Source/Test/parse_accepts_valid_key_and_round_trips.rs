//! # Compositional::Test::parse_accepts_valid_key_and_round_trips: parse accepts valid key and round trips

#[test]
fn Fn() {
	let Parsed =
		Node::Parse::Fn("material:surface").expect("a valid node parses");

	assert_eq!(
		Parsed,
		Node::From_Kind::Fn("material", "surface").expect("material node")
	);

	assert_eq!(Node::Key::Fn(&Parsed), "material:surface");

	assert_eq!(Node::Parse::Fn(&Node::Key::Fn(&Parsed)), Some(Parsed));
}

use crate::Graph::Vocabulary::Node;
