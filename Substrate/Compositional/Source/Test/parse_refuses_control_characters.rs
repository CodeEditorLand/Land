//! # Compositional::Test::parse_refuses_control_characters: parse refuses control characters

#[test]
fn Fn() {
	for Name in ["a\tb", "a\nb", "a\rb"] {
		assert_eq!(
			Node::Parse::Fn(&format!("material:{Name}")),
			None,
			"control characters in `{Name:?}` are refused"
		);
	}
}

use crate::Graph::Vocabulary::Node;
