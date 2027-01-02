//! # Connective::Test::Round::Cell_Normalise_And_Selectors: cell normalise sorts ports and attributes while selectors and digest still agree

#[test]
fn Fn() {
	let Cell = Cell::New::Fn(
		"c".to_string(),
		vec![
			Port::New::Fn("z", Port_Direction::Out, Port_Kind::Token),
			Port::New::Fn("a", Port_Direction::In, Port_Kind::Token),
		],
		vec![Attribute::New::Fn("k2", "v"), Attribute::New::Fn("k1", "v")],
		String::new(),
		String::new(),
	);

	assert!(Cell::Has_Port::Fn(&Cell, "a"));

	assert!(!Cell::Has_Port::Fn(&Cell, "missing"));

	assert_eq!(Cell::Ports_Of::Fn(&Cell, Port_Direction::In).len(), 1);

	assert_eq!(Cell::Ports_Of::Fn(&Cell, Port_Direction::Out).len(), 1);

	assert!(Cell::Has_Attribute::Fn(&Cell, "k1"));

	assert_eq!(
		Cell::Attribute::Fn(&Cell, "k2").map(|Each| Each.Body.Value.as_str()),
		Some("v")
	);

	let Normal = Cell::Normalise::Fn(&Cell);

	assert_eq!(Normal.Body.Ports[0].Body.Name, "a");

	assert_eq!(Normal.Body.Attributes[0].Body.Name, "k1");

	assert_eq!(Cell::Normalise::Fn(&Normal), Normal);

	assert_eq!(Cell::Digest::Fn(&Normal), Cell::Digest::Fn(&Cell));
}

use Compositional::Graph::{
	Structure::{Attribute, Cell, Port},
	Vocabulary::{
		Port_Direction::VocabularyPort_Direction as Port_Direction,
		Port_Kind::VocabularyPort_Kind as Port_Kind,
	},
};
