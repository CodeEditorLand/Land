//! # Connective::Test::Round: graph, cell, port, attribute and build round-trips
//!
//! ## Contract
//!
//! - `Compositional::Graph::Connective::Fold(<Nodes>, <Connections>) -> Result`
//!   MUST refuse a dangling connection and a cycle (mechanism: `Result`), and
//!   MUST deduplicate nodes and connections.
//! - `Compositional::Graph::Connective::Text()`/`Parse` MUST round-trip and
//!   keep the digest; `Check_Digest()` and `Validate()` MUST accept a folded
//!   graph and MUST refuse a dangling connection (mechanism: `Result`).
//! - `Cell::Check()` MUST refuse an unnamed port; `Cell::Normalise()` MUST sort
//!   ports and attributes and keep the digest stable; `Has_Port`, `Ports_Of`,
//!   `Has_Attribute` and `Attribute` MUST report the expected members.
//! - `Port::Text()`/`Parse` and `Attribute::Text()`/`Parse` MUST round-trip
//!   tab-separated records and MUST return `None` for missing, empty, extra or
//!   unknown fields (mechanism: `Option`).
//! - `Activation`/`Receipt` MUST round-trip through `Text()`/`Parse`, pass
//!   `Check()` and report `Passed()` for `Completed`.
//! - `Closure(<Root>)` MUST follow dependency edges; `Roots()` and `Leaves()`
//!   MUST report the graph ends; `Subgraph` MUST keep only the named nodes and
//!   their connections; `Merge` MUST combine graphs and keep a valid digest.
//! - `Assembly_Graph` MUST build the material, provider and requirement nodes
//!   with three connections and a valid digest.
//! - `Node::Parse`/`Connection::Parse` MUST invert `Key()` and MUST return
//!   `None` for unknown or empty keys (mechanism: `Option`).
//! - `Edge`, `Port_Direction` and `Port_Kind` MUST round-trip `Name()`/`Parse`.
//! - `Build::Parse` MUST round-trip `Text()`/`Digest()`; `Watch_Exact` MUST
//!   keep duplicates.
//!
//! ## Limits
//!
//! - Only the fixed graphs and vocabulary values in the tests are exercised;
//!   arbitrary graph shapes are not enumerated.
//! - No store, filesystem or network access is performed.
//!
//! Because: the backplane graph and its tab-separated records are the wire
//! format other Elements parse, so round-trip and refusal are the boundary.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Compositional::Graph::{
	Attribute,
	Cell,
	Connection,
	Connective as Connective_Type,
	Edge,
	Node,
	Port,
	Port_Direction,
	Port_Kind,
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

	let Graph = Connective_Type::Fold(Nodes, Connections).expect("fold");

	let Parsed = Connective_Type::Parse(&Graph.Text()).expect("parse");

	assert_eq!(Graph.Text(), Parsed.Text());

	assert_eq!(Graph.Digest, Parsed.Digest);

	assert!(Parsed.Check_Digest());

	assert!(Parsed.Validate().is_ok());

	assert!(Connective_Type::Parse("not-a-graph-line").is_err());

	assert!(Connective_Type::Parse(&format!("{}\n\n", Parsed.Text())).is_ok());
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

	let Parsed = Cell::Parse(&Good.Text()).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Parsed.Text(), Good.Text());

	assert_eq!(Parsed.Digest(), Good.Digest());
}

#[test]
fn Cell_Normalise_And_Selectors() {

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

#[test]
fn Port_Text_Round_Trips() {

	let Port = Port::New("input", Port_Direction::In, Port_Kind::Token);

	assert_eq!(Port.Text(), "port\tinput\tin\ttoken");

	assert!(Port.Check().is_ok());

	let Parsed = Port::Parse(&Port.Text()).expect("parse");

	assert_eq!(Parsed, Port);

	assert_eq!(Parsed.Text(), Port.Text());

	assert_eq!(Port::Parse(""), None);

	assert_eq!(Port::Parse("port\tinput\tin"), None);

	assert_eq!(Port::Parse("port\tinput\tsideways\ttoken"), None);

	assert_eq!(Port::Parse("port\tinput\tin\tnonsense"), None);

	assert_eq!(Port::Parse("port\t\tin\ttoken"), None);

	assert_eq!(Port::Parse("node\tinput\tin\ttoken"), None);

	assert_eq!(Port::Parse("port\tinput\tin\ttoken\textra"), None);
}

#[test]
fn Attribute_Text_Round_Trips() {

	let Attribute = Attribute::New("mode", "fast");

	assert_eq!(Attribute.Text(), "attr\tmode\tfast");

	assert!(Attribute.Check().is_ok());

	let Parsed = Attribute::Parse(&Attribute.Text()).expect("parse");

	assert_eq!(Parsed, Attribute);

	assert_eq!(Parsed.Text(), Attribute.Text());

	assert_eq!(Attribute::Parse(""), None);

	assert_eq!(Attribute::Parse("attr\tmode"), None);

	assert_eq!(Attribute::Parse("attr\t\tfast"), None);

	assert_eq!(Attribute::Parse("attr\tmode\tfast\textra"), None);

	assert_eq!(Attribute::Parse("port\tmode\tfast"), None);

	assert_eq!(Attribute::Parse("attr\tmode\tfast\n"), None);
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

	let Graph = Connective_Type::Fold(
		vec![Assembly.clone(), First.clone(), Second.clone(), Detached.clone()],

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

	let Kept =
		Graph.Subgraph(&[Assembly.clone(), First.clone()]).expect("subgraph");

	assert_eq!(Kept.Nodes.len(), 2);

	assert_eq!(Kept.Connections.len(), 1);

	assert!(Kept.Validate().is_ok());

	let Other = Connective_Type::Fold(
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
fn Assembly_Graph_Builds_Materials_And_Providers() {

	let Graph = Compositional::Graph::Assembly_Graph(
		"Core",

		&["Seal".to_string()],

		&["clock".to_string()],

		&["table".to_string()],

		&[],
	)
	.expect("assembly graph");

	assert_eq!(Graph.Nodes.len(), 4);

	assert_eq!(Graph.Connections.len(), 3);

	assert!(Graph.Validate().is_ok());

	assert!(Graph.Check_Digest());

	let Root = Node::Assembly("Core".to_string());

	assert_eq!(Graph.Closure(&Root).len(), 4);
}

#[test]
fn Fold_Refuses_A_Dangling_Connection() {

	let Why = Connective_Type::Fold(
		vec![Node::Assembly("A".to_string())],

		vec![Connection::New(
			Node::Assembly("A".to_string()),

			Edge::Uses,

			Node::Material("Missing".to_string()),
		)],
	)
	.expect_err("dangling refused");

	assert!(Why.Text().contains("missing node"));
}

#[test]
fn Fold_Deduplicates_Nodes_And_Connections() {

	let Assembly = Node::Assembly("A".to_string());

	let Material = Node::Material("Seal".to_string());

	let Connection =
		Connection::New(Assembly.clone(), Edge::Uses, Material.clone());

	let Graph = Connective_Type::Fold(
		vec![Assembly.clone(), Material.clone(), Assembly.clone()],

		vec![Connection.clone(), Connection],
	)
	.expect("fold");

	assert_eq!(Graph.Nodes.len(), 2);

	assert_eq!(Graph.Connections.len(), 1);

	assert!(Graph.Check_Digest());

	assert_eq!(Graph.Find(&Assembly.Key()), Some(&Assembly));

	assert!(Graph.Find("missing:x").is_none());
}

#[test]
fn Fold_Refuses_A_Cycle() {

	let Why = Connective_Type::Fold(
		vec![Node::Assembly("A".to_string()), Node::Assembly("B".to_string())],

		vec![
			Connection::New(
				Node::Assembly("A".to_string()),

				Edge::Uses,

				Node::Assembly("B".to_string()),
			),

			Connection::New(
				Node::Assembly("B".to_string()),

				Edge::Uses,

				Node::Assembly("A".to_string()),
			),
		],
	)
	.expect_err("cycle refused");

	assert!(Why.Text().contains("cycle"));

	assert!(format!("{Why}").contains("A"));
}

#[test]
fn Subgraph_Empty_Keep_Is_Empty() {

	let Graph = Connective_Type::Fold(
		vec![Node::Assembly("Cache".to_string())],

		Vec::new(),
	)
	.expect("fold");

	let Empty = Graph.Subgraph(&[]).expect("subgraph");

	assert!(Empty.Nodes.is_empty());

	assert!(Empty.Connections.is_empty());

	assert!(Empty.Validate().is_ok());
}

#[test]
fn Validate_Refuses_Dangling_Connection() {

	let Graph = Connective_Type {
		Connections:vec![Connection::New(
			Node::Assembly("Cache".to_string()),

			Edge::Uses,

			Node::Material("Missing".to_string()),
		)],

		Digest:String::new(),

		Nodes:vec![Node::Assembly("Cache".to_string())],
	};

	assert!(Graph.Validate().is_err());
}

#[test]
fn Node_And_Connection_Round_Trip() {

	for Each in [
		Node::Material("Seal".to_string()),

		Node::Provider("clock".to_string()),

		Node::Assembly("Cache".to_string()),

		Node::Cell("Build".to_string()),

		Node::Route("Open".to_string()),
	] {
		assert_eq!(Node::Parse(&Each.Key()), Some(Each.clone()));

		assert!(Each.Check().is_ok());
	}

	let Connection = Connection::New(
		Node::Assembly("Cache".to_string()),

		Edge::Uses,

		Node::Material("Seal".to_string()),
	);

	assert_eq!(Connection::Parse(&Connection.Key()), Some(Connection.clone()));

	assert!(Connection.Check().is_ok());

	assert!(Node::Parse("unknown:x").is_none());

	assert!(Node::Parse("material:").is_none());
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

	let mut Build = Compositional::Build::Build::New();

	Build
		.Watch("Cargo.toml")
		.Check("land_cap_window")
		.Flag("alpha")
		.Value("mode", "fast");

	let Text = Build.Text();

	let Parsed = Compositional::Build::Build::Parse(&Text).expect("parse");

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Build.Digest());

	assert!(Parsed.Validate().is_ok());

	let mut Exact = Compositional::Build::Build::New();

	Exact.Watch_Exact("Cargo.toml").Watch_Exact("Cargo.toml");

	assert_eq!(Exact.Lines().len(), 2);
}
