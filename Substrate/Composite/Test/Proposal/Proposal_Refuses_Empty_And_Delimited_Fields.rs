//! # Composite::Test::Proposal::Proposal_Refuses_Empty_And_Delimited_Fields: proposal refuses empty and delimited fields

#[test]
fn Fn() {
	assert!(
		Proposal::New::Fn("", "t", "i", "Rest", vec![], vec![], vec![], vec![])
			.is_err(),
		"empty id must be refused"
	);

	assert!(
		Proposal::New::Fn(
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
	Structure::{Atlas::Node::Struct as Node, Proposal::Proposal},
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};

use crate::Support::Sample::Fn as Sample;
