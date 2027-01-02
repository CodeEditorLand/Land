//! # Connective::Test::Round::Port_Text_Round_Trips: port text round trips

#[test]
fn Fn() {
	let Port = Port::New::Fn("input", Port_Direction::In, Port_Kind::Token);

	let Text = Port::Text::Fn(&Port);

	assert_eq!(Text, "port\tinput\tin\ttoken");

	assert!(Port::Check::Fn(&Port).is_ok());

	let Parsed = Port::Parse::Fn(&Text).expect("parse");

	assert_eq!(Parsed, Port);

	assert_eq!(Port::Text::Fn(&Parsed), Text);

	assert_eq!(Port::Parse::Fn(""), None);

	assert_eq!(Port::Parse::Fn("port\tinput\tin"), None);

	assert_eq!(Port::Parse::Fn("port\tinput\tsideways\ttoken"), None);

	assert_eq!(Port::Parse::Fn("port\tinput\tin\tnonsense"), None);

	assert_eq!(Port::Parse::Fn("port\t\tin\ttoken"), None);

	assert_eq!(Port::Parse::Fn("node\tinput\tin\ttoken"), None);

	assert_eq!(Port::Parse::Fn("port\tinput\tin\ttoken\textra"), None);
}

use Compositional::Graph::{
	Structure::Port,
	Vocabulary::{
		Port_Direction::VocabularyPort_Direction as Port_Direction,
		Port_Kind::VocabularyPort_Kind as Port_Kind,
	},
};
