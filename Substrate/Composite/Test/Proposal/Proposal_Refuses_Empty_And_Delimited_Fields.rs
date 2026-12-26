//! # Composite::Test::Proposal::Proposal_Refuses_Empty_And_Delimited_Fields

#[test]
fn Fn() {

	assert!(
		Proposal::New("", "t", "i", "Rest", vec![], vec![], vec![], vec![])
			.is_err(),

		"empty id must be refused"
	);

	assert!(
		Proposal::New(
			"c",

			"bad|title",

			"i",

			"Rest",

			vec![],

			vec![],

			vec![],

			vec![]
		)
		.is_err(),

		"pipe in title must be refused"
	);
}

use Composite::{
	Structure::{
		Atlas::Node::Struct as Node,
		Proposal::Proposal::Struct as Proposal,
	},
	Vocabulary::{
		Dialect::Dialect::Struct as Dialect,
		Export::Export::Struct as Export,
	},
};

use crate::Support::Sample::Fn as Sample;
