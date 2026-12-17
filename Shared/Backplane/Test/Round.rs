//! Round-trip and validation tests for the backplane vocabulary.

use ::Backplane::{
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

#[test]
fn Closure_Follows_Dependency_Edges() {
	let Assembly = Node::Assembly("Maintain".to_string());
	let First = Node::Material("Build".to_string());
	let Second = Node::Material("Store".to_string());
	let Detached = Node::Material("Unrelated".to_string());

	let Graph = Backplane::Fold(
		vec![
			Assembly.clone(),
			First.clone(),
			Second.clone(),
			Detached.clone(),
		],
		vec![
			Connection::New(Assembly.clone(), Edge::Uses, First.clone()),
			Connection::New(First.clone(), Edge::Requires, Second.clone()),
			Connection::New(Second.clone(), Edge::Evidences, Detached.clone()),
		],
	)
	.expect("fold");

	let Closed = Graph.Closure(&Assembly);

	assert_eq!(Closed.len(), 3);
	assert!(Closed.contains(&Assembly));
	assert!(Closed.contains(&First));
	assert!(Closed.contains(&Second));
	assert!(!Closed.contains(&Detached));

	assert_eq!(Graph.Roots(), vec![&Assembly]);
	assert_eq!(Graph.Leaves(), vec![&Detached]);

	let Kept = Graph.Subgraph(&[Assembly.clone(), First.clone()]).expect("subgraph");

	assert_eq!(Kept.Nodes.len(), 2);
	assert_eq!(Kept.Connections.len(), 1);
	assert!(Kept.Validate().is_ok());

	let Other = Backplane::Fold(
		vec![Detached.clone(), Node::Material("Extra".to_string())],
		vec![Connection::New(
			Detached.clone(),
			Edge::Evidences,
			Node::Material("Extra".to_string()),
		)],
	)
	.expect("other");

	let Merged = Graph.Merge(&Other).expect("merge");

	assert_eq!(Merged.Nodes.len(), 5);
	assert!(Merged.Validate().is_ok());
	assert!(Merged.Check_Digest());
}

#[test]
fn Vocabulary_Enums_Round_Trip() {
	for Each in Edge::All() {
		assert_eq!(Edge::Parse(Each.Name()), Some(Each));
	}

	for Each in Port_Direction::All() {
		assert_eq!(Port_Direction::Parse(Each.Name()), Some(Each));
	}

	for Each in Port_Kind::All() {
		assert_eq!(Port_Kind::Parse(Each.Name()), Some(Each));
	}
}

#[test]
fn Build_Text_Round_Trips() {
	let mut Build = ::Backplane::Build::Build::New();

	Build
		.Watch("Cargo.toml")
		.Check("land_cap_window")
		.Flag("alpha")
		.Value("mode", "fast");

	let Text = Build.Text();

	let Parsed = ::Backplane::Build::Build::Parse(&Text).expect("parse");

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Build.Digest());

	assert!(Parsed.Validate().is_ok());
}
