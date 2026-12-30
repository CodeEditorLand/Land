//! # Connective::Test::Round::Build_Text_Round_Trips

#[test]
fn Fn() {

	let mut Build = Compositional::Build::Build::Struct::New();

	Build
		.Watch("Cargo.toml")
		.Check("land_cap_window")
		.Flag("alpha")
		.Value("mode", "fast");

	let Text = Build.Text();

	let Parsed =
		Compositional::Build::Build::Struct::Parse(&Text).expect("parse");

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Build.Digest());

	assert!(Parsed.Validate().is_ok());

	let mut Exact = Compositional::Build::Build::Struct::New();

	Exact.Watch_Exact("Cargo.toml").Watch_Exact("Cargo.toml");

	assert_eq!(Exact.Lines().len(), 2);
}

use Compositional::Graph::{
	Structure::{
		Attribute::Struct as Attribute,
		Cell::Struct as Cell,
		Connection::Struct as Connection,
		Connective::Struct as Connective_Type,
		Port::Struct as Port,
	},
	Vocabulary::{
		Edge::Enum as Edge,
		Node::Enum as Node,
		Port_Direction::Enum as Port_Direction,
		Port_Kind::Enum as Port_Kind,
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
