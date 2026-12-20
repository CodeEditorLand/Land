//! # Tabular::Test::Filter: JSON row predicate expressions
//!
//! ## Contract
//!
//! - `Filter::Allows(<Expr>, <Row>)` MUST evaluate a conjunction of
//!   `Field=Value` and `Field!=Value` terms over a JSON object, comparing string
//!   values directly and other JSON values through their JSON text.
//! - It MUST return `false` for a malformed term: no operator, an empty field or
//!   expected value, an empty term, or an empty expression.
//! - A missing field MUST fail the term for both `=` and `!=`.
//!
//! ## Limits
//!
//! - Covers only flat JSON objects and the `=`/`!=` operators; escaping, nested
//!   fields and other operators are not tested.
//! - `Allows` reports refusal as `false` without naming the syntax error.
//!
//! Because: callers rely on malformed expressions failing closed, never
//! silently allowing a row.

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

use serde_json::json;
use Tabular::Filter::Allows;

#[test]
fn Allows_Evaluates_Conjunctions_And_Negations() {
	let Row = json!({ "count": 2, "draft": false, "sender": "alice" });

	assert!(Allows("sender=alice", &Row));

	assert!(Allows("sender!=bob", &Row));

	assert!(!Allows("sender=bob", &Row));

	assert!(!Allows("sender!=alice", &Row));

	assert!(Allows("sender=alice && draft=false", &Row));

	assert!(Allows("sender=alice && count=2 && draft!=true", &Row));

	assert!(!Allows("sender=alice && count=3", &Row));

	assert!(Allows("  sender = alice  &&  count != 3  ", &Row));
}

#[test]
fn Allows_Fails_A_Missing_Field_For_Both_Operators() {
	let Row = json!({ "sender": "alice" });

	assert!(!Allows("missing=anything", &Row));

	assert!(!Allows("missing!=anything", &Row));

	assert!(!Allows("sender=alice && missing=x", &Row));
}

#[test]
fn Allows_Refuses_Malformed_Terms_And_Expressions() {
	let Row = json!({ "sender": "alice" });

	assert!(!Allows("sender alice", &Row));

	assert!(!Allows("sender=", &Row));

	assert!(!Allows("=alice", &Row));

	assert!(!Allows("sender!= ", &Row));

	assert!(!Allows("sender=alice &&", &Row));

	assert!(!Allows("&& sender=alice", &Row));

	assert!(!Allows("sender=alice && && draft=false", &Row));

	assert!(!Allows("", &Row));

	assert!(!Allows("   ", &Row));
}

#[test]
fn Allows_Compares_Non_String_Values_As_JSON_Text() {
	let Row = json!({ "count": 2, "draft": false, "nothing": null });

	assert!(Allows("count=2", &Row));

	assert!(Allows("draft=false", &Row));

	assert!(Allows("nothing=null", &Row));

	assert!(!Allows("count=two", &Row));

	assert!(!Allows("count=2", &json!("not an object")));
}
