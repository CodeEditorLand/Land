//! # Composite::Test::Atlas: nested nodes, cycles and round-trips
//!
//! ## Contract
//!
//! - `Atlas::New` MUST accept a valid parented tree, sort nodes by id and
//!   produce a deterministic digest.
//! - `Atlas::New` MUST refuse duplicate ids, missing parents, self-parents,
//!   parent cycles and duplicate attribute keys.
//! - `Text`/`Parse` MUST round-trip; `Find`, `Children` and `Depth` MUST read
//!   the tree.
//!
//! ## Limits
//!
//! - Fixed fixture only; no filesystem walk or parser.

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

use Composite::Atlas::{Atlas, Node};

/// A small nested fixture.
fn Sample() -> Atlas {
	Atlas::New(vec![
		Node::New("Land", "Workspace", None, &[]),
		Node::New("Land/Element", "Directory", Some("Land"), &[]),
		Node::New(
			"Land/Element/Exchange",
			"Directory",
			Some("Land/Element"),
			&[("owner", "Exchange")],
		),
		Node::New(
			"Land/Element/Exchange/Cases.rs",
			"File",
			Some("Land/Element/Exchange"),
			&[("language", "Rust")],
		),
	])
	.expect("sample atlas")
}

#[test]
fn Atlas_Builds_Children_And_Depths() {
	let Each = Sample();

	assert_eq!(Each.Count(), 4);

	assert_eq!(Each.Depth("Land"), Some(0));

	assert_eq!(Each.Depth("Land/Element/Exchange/Cases.rs"), Some(3));

	assert_eq!(Each.Children("Land/Element").len(), 1);

	assert!(Each.Find("Land/Element/Exchange").is_some());

	assert!(Each.Check().is_ok());
}

#[test]
fn Atlas_Text_Round_Trips() {
	let Each = Sample();

	let Parsed = Atlas::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest, Parsed.Digest);
}

#[test]
fn Atlas_Refuses_Bad_Trees() {
	let Root = Node::New("Land", "Workspace", None, &[]);

	let Duplicate = Atlas::New(vec![Root.clone(), Root.clone()]);

	assert!(Duplicate.is_err(), "duplicate id must be refused");

	let Missing = Atlas::New(vec![Node::New(
		"Land/Orphan",
		"File",
		Some("Land/Missing"),
		&[],
	)]);

	assert!(Missing.is_err(), "missing parent must be refused");

	let Self_Parent = Atlas::New(vec![Node::New(
		"Land/Self",
		"File",
		Some("Land/Self"),
		&[],
	)]);

	assert!(Self_Parent.is_err(), "self-parent must be refused");

	let Cycle = Atlas::New(vec![
		Node::New("A", "Dir", Some("B"), &[]),
		Node::New("B", "Dir", Some("A"), &[]),
	]);

	assert!(Cycle.is_err(), "parent cycle must be refused");

	let Duplicate_Attribute = Atlas::New(vec![Node::New(
		"Land/File",
		"File",
		None,
		&[("kind", "one"), ("kind", "two")],
	)]);

	assert!(
		Duplicate_Attribute.is_err(),
		"duplicate attribute must be refused"
	);
}

#[test]
fn Atlas_Is_Deterministic() {
	let Forward = Sample();

	let Reverse = Atlas::New(Sample().Nodes.into_iter().rev().collect())
		.expect("reversed");

	assert_eq!(Forward.Digest, Reverse.Digest);
}
