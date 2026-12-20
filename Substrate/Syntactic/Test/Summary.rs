//! # Syntactic::Test::Summary: summary shape, counts and serialization
//!
//! ## Contract
//!
//! - `Summary::Type::New` MUST keep language, items, imports and bytes.
//! - `Count(<Kind>)` MUST count only items of that kind in source order.
//! - The summary MUST round-trip through JSON (serde).
//!
//! ## Limits
//!
//! - Does not parse source; parser behavior is covered by `Test::Library`.
//! - Order is asserted only as stored; no canonical sorting is promised.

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

use Syntactic::Summary;

#[test]
fn new_keeps_language_items_imports_and_bytes() {
	let Items = vec![
		Summary::Item {
			Kind:String::from("struct"),
			Name:String::from("Beta"),
		},
		Summary::Item { Kind:String::from("fn"), Name:String::from("Epsilon") },
	];

	let Imports = vec![String::from("std::fmt"), String::from("crate::a")];

	let One = Summary::Type::New("Rust", Items.clone(), Imports.clone(), 42);

	assert_eq!(One.Language, "Rust");

	assert_eq!(One.Items, Items);

	assert_eq!(One.Imports, Imports);

	assert_eq!(One.Bytes, 42);
}

#[test]
fn count_counts_only_the_requested_kind() {

	let One = Summary::Type::New(
		"TypeScript",

		vec![
			Summary::Item {
				Kind:String::from("class"),
				Name:String::from("A"),
			},

			Summary::Item {
				Kind:String::from("function"),
				Name:String::from("f"),
			},

			Summary::Item {
				Kind:String::from("class"),
				Name:String::from("B"),
			},
		],

		vec![],

		0,
	);

	assert_eq!(One.Count("class"), 2);

	assert_eq!(One.Count("function"), 1);

	assert_eq!(One.Count("missing"), 0);
}

#[test]
fn summary_round_trips_through_json() {

	let One = Summary::Type::New(
		"Rust",

		vec![Summary::Item {
			Kind:String::from("mod"),
			Name:String::from("Alpha"),
		}],

		vec![String::from("std::fmt")],

		17,
	);

	let Text = serde_json::to_string(&One).expect("serializes");

	let Back:Summary::Type = serde_json::from_str(&Text).expect("deserializes");

	assert_eq!(Back, One);
}
