//! # Connective::Test::Round::Cell_Normalise_And_Selectors

#[test]
fn Fn() {
	let Cell = Cell::New(
		"c".to_string(),
		vec![
			Port::New("z", Port_Direction::Out, Port_Kind::Token),
			Port::New("a", Port_Direction::In, Port_Kind::Token),
		],
		vec![Attribute::New("k2", "v"), Attribute::New("k1", "v")],
		String::new(),
		String::new(),
	);

	assert!(Cell.Has_Port("a"));

	assert!(!Cell.Has_Port("missing"));

	assert_eq!(Cell.Ports_Of(Port_Direction::In).len(), 1);

	assert_eq!(Cell.Ports_Of(Port_Direction::Out).len(), 1);

	assert!(Cell.Has_Attribute("k1"));

	assert_eq!(Cell.Attribute("k2").map(|Each| Each.Value.as_str()), Some("v"));

	let Normal = Cell.Normalise();

	assert_eq!(Normal.Ports[0].Name, "a");

	assert_eq!(Normal.Attributes[0].Name, "k1");

	assert_eq!(Normal.Normalise(), Normal);

	assert_eq!(Normal.Digest(), Cell.Digest());
}

use Compositional::Graph::{
	Structure::{
		Attribute::StructureAttribute as Attribute,
		Cell::StructureCell as Cell,
		Connection::StructureConnection as Connection,
		Connective::StructureConnective as Connective_Type,
		Port::StructurePort as Port,
	},
	Vocabulary::{
		Edge::VocabularyEdge as Edge,
		Node::VocabularyNode as Node,
		Port_Direction::VocabularyPort_Direction as Port_Direction,
		Port_Kind::VocabularyPort_Kind as Port_Kind,
	},
};
use Operational::Activation::{
	Activation,
	Cue,
	Guard,
	Invocation,
	Machine,
	Outcome,
	Reason,
	Receipt,
	State,
};
