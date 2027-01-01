//! # Composite::Test::Proposal::Proposal_Refuses_Duplicates

#[test]
fn Fn() {

	let Dialect = Dialect::New("rest.schema", "0.1", &["schema"]);

	assert!(
		Proposal::New::Fn(
			"c",

			"t",

			"i",

			"Rest",

			vec![Dialect.clone(), Dialect],

			vec![],

			vec![],

			vec![],
		)
		.is_err(),

		"duplicate dialect must be refused"
	);

	let Export = Export::New(
		"Rest/schema",

		"Rest",

		"rest.schema",

		"schema",

		"Composite/Dialect",

		"0.1",

		&[],

		&[],

		&[],

		&[],

		"Export.rs",
	);

	assert!(
		Proposal::New::Fn(
			"c",

			"t",

			"i",

			"Rest",

			vec![],

			vec![Export.clone(), Export],

			vec![],

			vec![],
		)
		.is_err(),

		"duplicate export must be refused"
	);

	let Node = Node::New::Fn("Land/A", "Directory", None, &[]);

	assert!(
		Proposal::New::Fn(
			"c",

			"t",

			"i",

			"Rest",

			vec![],

			vec![],

			vec![Node.clone(), Node],

			vec![],
		)
		.is_err(),

		"duplicate node must be refused"
	);

	assert!(
		Proposal::New::Fn(
			"c",

			"t",

			"i",

			"Rest",

			vec![],

			vec![],

			vec![],

			vec!["same".to_string(), "same".to_string()],
		)
		.is_err(),

		"duplicate constraint must be refused"
	);
}

use Composite::{
	Structure::{
		Atlas::Node,
		Proposal::Proposal as Proposal,
	},
	Vocabulary::{
		Dialect::Dialect::DialectDialect as Dialect,
		Export::Export::ExportExport as Export,
	},
};

use crate::Support::Sample::Fn as Sample;
