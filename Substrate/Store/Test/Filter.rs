//! # Store::Filter test: row-level filters name their table and evaluate a row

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

use std::path::PathBuf;

use Store::Filter;

mod Support;

use Support::Scratch;

#[test]
fn a_filter_allows_only_matching_rows() {
	let At = Scratch("allows");

	Filter::Write(
		&At,
		&[Filter::Type {
			Id:"Message/Owner".to_string(),
			Table:"Message".to_string(),
			Expr:"sender=alice && draft!=true".to_string(),
		}],
	)
	.expect("write filter");

	let Alice = serde_json::json!({ "sender": "alice", "draft": false });

	let Bob = serde_json::json!({ "sender": "bob", "draft": false });

	let Draft = serde_json::json!({ "sender": "alice", "draft": true });

	assert!(Filter::Permits(&At, "Message", &Alice).expect("permits"));

	assert!(!Filter::Permits(&At, "Message", &Bob).expect("permits"));

	assert!(!Filter::Permits(&At, "Message", &Draft).expect("permits"));

	assert!(Filter::Permits(&At, "Other", &Bob).expect("no filters allow"));

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_malformed_expression_refuses_the_row() {
	let Row = serde_json::json!({ "sender": "alice" });

	assert!(Filter::Allows("sender=alice", &Row));

	assert!(!Filter::Allows("sender alice", &Row));

	assert!(!Filter::Allows("sender=", &Row));
}
