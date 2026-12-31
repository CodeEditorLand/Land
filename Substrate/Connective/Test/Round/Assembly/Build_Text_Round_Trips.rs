//! # Connective::Test::Round::Build_Text_Round_Trips

#[test]
fn Fn() {
	let mut Build = Compositional::Build::Build::BuildBuild::New();

	Build
		.Watch("Cargo.toml")
		.Check("land_cap_window")
		.Flag("alpha")
		.Value("mode", "fast");

	let Text = Build.Text();

	let Parsed =
		Compositional::Build::Build::BuildBuild::Parse(&Text).expect("parse");

	assert_eq!(Parsed.Text(), Text);

	assert_eq!(Parsed.Digest(), Build.Digest());

	assert!(Parsed.Validate().is_ok());

	let mut Exact = Compositional::Build::Build::BuildBuild::New();

	Exact.Watch_Exact("Cargo.toml").Watch_Exact("Cargo.toml");

	assert_eq!(Exact.Lines().len(), 2);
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
