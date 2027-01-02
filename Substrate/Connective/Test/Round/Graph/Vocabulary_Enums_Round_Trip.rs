//! # Connective::Test::Round::Vocabulary_Enums_Round_Trip: vocabulary enums round trip

#[test]
fn Fn() {
	for Each in Edge::ALL {
		assert_eq!(Edge::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in Port_Direction::ALL {
		assert_eq!(Port_Direction::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in Port_Kind::ALL {
		assert_eq!(Port_Kind::From_Str(Each.As_Str()), Some(*Each));
	}
}

use Compositional::Graph::Vocabulary::{
	Edge::VocabularyEdge as Edge,
	Port_Direction::VocabularyPort_Direction as Port_Direction,
	Port_Kind::VocabularyPort_Kind as Port_Kind,
};
