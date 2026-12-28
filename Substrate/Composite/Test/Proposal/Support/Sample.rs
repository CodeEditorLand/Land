//! # Composite::Test::Proposal::Support::Sample: A small proposal fixture.

pub fn Fn() -> Proposal {

	Proposal::New(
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

		vec![Node::New(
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
		Atlas::Node::Struct as Node,
		Proposal::Proposal::Struct as Proposal,
	},
	Vocabulary::{
		Dialect::Dialect::Struct as Dialect,
		Export::Export::Struct as Export,
	},
};
