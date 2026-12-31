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
		Atlas::Node::AtlasNode as Node,
		Proposal::Proposal::ProposalProposal as Proposal,
	},
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};

use crate::Support::Sample::Fn as Sample;
