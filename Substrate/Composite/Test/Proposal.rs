//! # Composite::Test::Proposal: proposal values, round-trips and refusals
//!
//! ## Contract
//!
//! - `Proposal::New` MUST sort collections, set a stable digest and pass
//!   `Check`; `Text`/`Parse` MUST round-trip.
//! - `Check` MUST refuse duplicate dialect names, export ids, node ids and
//!   constraints, and empty or delimiter-bearing header fields.
//!
//! ## Limits
//!
//! - Fixed fixtures only; no Atlas diff or filesystem.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Composite::{
	Atlas::Node,
	Dialect::Dialect,
	Export::Export,
	Proposal::Proposal,
};

/// A small proposal fixture.
fn Sample() -> Proposal {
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

#[test]
fn Proposal_Text_Round_Trips() {
	let Each = Sample();

	assert!(Each.Check().is_ok());

	assert_eq!(Each.Digest.len(), 64);

	let Parsed = Proposal::Parse(&Each.Text()).expect("parse proposal");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest, Parsed.Digest);
}

#[test]
fn Proposal_Refuses_Duplicates() {
	let Dialect = Dialect::New("rest.schema", "0.1", &["schema"]);

	assert!(
		Proposal::New(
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
		Proposal::New(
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

	let Node = Node::New("Land/A", "Directory", None, &[]);

	assert!(
		Proposal::New(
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
		Proposal::New(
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

#[test]
fn Proposal_Refuses_Empty_And_Delimited_Fields() {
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
