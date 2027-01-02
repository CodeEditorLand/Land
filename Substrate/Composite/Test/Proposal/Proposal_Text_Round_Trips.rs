//! # Composite::Test::Proposal::Proposal_Text_Round_Trips: proposal text round trips

#[test]
fn Fn() {
	let Each = Sample();

	assert!(Proposal::Check::Fn(&Each).is_ok());

	assert_eq!(Each.Body.Digest.len(), 64);

	let Parsed = Proposal::Parse::Fn(&Proposal::Text::Fn(&Each))
		.expect("parse proposal");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Body.Digest, Parsed.Body.Digest);
}

use Composite::{
	Structure::{Atlas::Node::Struct as Node, Proposal::Proposal},
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};

use crate::Support::Sample::Fn as Sample;
