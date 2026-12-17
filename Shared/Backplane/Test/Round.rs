//! Round-trip and validation tests for the backplane vocabulary.

use Backplane::{
	Activation::{
		Activation,
		Cue,
		Guard,
		Invocation,
		Machine,
		Outcome,
		Reason,
		Receipt,
		State,
	},
	Attribute,
	Backplane,
	Cell,
	Connection,
	Edge,
	Node,
	Port,
	Port_Direction,
	Port_Kind,
};

#[test]
fn Graph_Text_Round_Trips() {
	let Nodes = vec![
		Node::Material("Seal".to_string()),
		Node::Cell("Build".to_string()),
	];

	let Connections = vec![Connection::New(
		Node::Cell("Build".to_string()),
		Edge::Uses,
		Node::Material("Seal".to_string()),
	)];

	let Graph = Backplane::Fold(Nodes, Connections).expect("fold");

	let Parsed = Backplane::Parse(&Graph.Text()).expect("parse");

	assert_eq!(Graph.Text(), Parsed.Text());
	assert_eq!(Graph.Digest, Parsed.Digest);
	assert!(Parsed.Check_Digest());
	assert!(Parsed.Validate().is_ok());
}

#[test]
fn Cell_Check_Refuses_An_Unnamed_Port() {
	let Bad = Cell::New(
		"c".to_string(),
		vec![Port::New("", Port_Direction::In, Port_Kind::Token)],
		Vec::new(),
		String::new(),
		String::new(),
	);

	assert!(Bad.Check().is_err());

	let Good = Cell::New(
		"c".to_string(),
		vec![Port::New("in", Port_Direction::In, Port_Kind::Token)],
		vec![Attribute::New("k", "v")],
		String::new(),
		String::new(),
	);

	assert!(Good.Check().is_ok());
}

#[test]
fn Activation_Receipt_Round_Trips() {
	let A = Activation::New_With(
		Cue::New("build", Machine::Build),
		Guard::New("allowed", true),
		State::Active,
		Reason::Allowed,
	);

	let R = Receipt::New(Invocation::New(A), Outcome::Completed, "evidence");

	let Parsed = Receipt::Parse(&R.Text()).expect("parse");

	assert_eq!(R.Text(), Parsed.Text());
	assert!(Parsed.Check().is_ok());
	assert!(R.Passed());
}
