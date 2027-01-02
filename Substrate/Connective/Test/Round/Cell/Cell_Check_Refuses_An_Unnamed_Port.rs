//! # Connective::Test::Round::Cell_Check_Refuses_An_Unnamed_Port: cell check refuses an unnamed port

#[test]
fn Fn() {
	assert!(
		Cell::Check::Fn(&Cell::New::Fn(
			"c".to_string(),
			vec![Port::New::Fn("", Port_Direction::In, Port_Kind::Token)],
			Vec::new(),
			String::new(),
			String::new(),
		))
		.is_err()
	);

	let Good = Cell::New::Fn(
		"c".to_string(),
		vec![Port::New::Fn("in", Port_Direction::In, Port_Kind::Token)],
		vec![Attribute::New::Fn("k", "v")],
		String::new(),
		String::new(),
	);

	assert!(Cell::Check::Fn(&Good).is_ok());

	let Text = Cell::Text::Fn(&Good);

	let Parsed = Cell::Parse::Fn(&Text).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Cell::Text::Fn(&Parsed), Text);

	assert_eq!(Cell::Digest::Fn(&Parsed), Cell::Digest::Fn(&Good));
}

use Compositional::Graph::{
	Structure::{Attribute, Cell, Port},
	Vocabulary::{
		Port_Direction::VocabularyPort_Direction as Port_Direction,
		Port_Kind::VocabularyPort_Kind as Port_Kind,
	},
};
