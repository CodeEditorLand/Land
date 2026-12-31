//! # Composite::Test::Proposal::Proposal_Text_Round_Trips

#[test]
fn Fn() {
	let Each = Sample();

	assert!(Each.Check().is_ok());

	assert_eq!(Each.Digest.len(), 64);

	let Parsed = Proposal::Parse(&Each.Text()).expect("parse proposal");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest, Parsed.Digest);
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
