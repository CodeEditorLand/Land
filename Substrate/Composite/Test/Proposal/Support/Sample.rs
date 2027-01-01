//! # Composite::Test::Proposal::Support::Sample: A small proposal fixture.

pub fn Fn() -> Proposal::Struct {

	Proposal::New::Fn(
		"proposal.rest.schema",

		"Rest schema operation",

		"Add a schema operation to the Rest dialect",

		"Rest",

		vec![Dialect::New("rest.schema", "0.1", &["schema"])],

		vec![Export::New(
			"Rest/schema",

			"Rest",

			"rest.schema",

			"schema",

			"Composite/Dialect",

			"0.1",

			&["source"],

			&["model"],

			&[],

			&[],

			"Element/Rest/Configuration/Source/Export.rs",
		)],

		vec![Node::New::Fn(
			"Land/Element/Rest/Catalog/Dialect/rest.schema",

			"Dialect",

			Some("Land/Element/Rest"),

			&[("version", "0.1")],
		)],

		vec!["no new host provider".to_string()],
	)
	.expect("sample proposal")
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
