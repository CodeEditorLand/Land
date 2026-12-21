//! # Constructive::Test::Registry: the registry fold and settlement factories
//!
//! ## Contract
//!
//! - `Registry::Fold_Registry(<Text>)` MUST fold a generated registry with
//!   `COUNT`, `DIGEST` and `ALL` into rows, and MUST refuse a COUNT mismatch, a
//!   DIGEST mismatch, a missing `ALL` or unparsable text (mechanism: `Result`).
//! - `Registry::Settlement_Registry(<Files>)` MUST produce a registry whose
//!   `Fold_Registry` returns the same file, count and digest rows.
//! - `Registry::Settlement_Template(<Files>)` MUST name the `Settlement` table
//!   and include every file with its count and digest.
//!
//! ## Limits
//!
//! - Exercises the pure fold and factories only; the `Settle` fixed point is
//!   exercised by the build-script gate (`cargo test -p Constructive`).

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

use Constructive::Registry::{
	Fold_Registry, Settlement_Registry, Settlement_Template,
};

fn Generated(Count:usize, Digest:&str, Rows:&[(&str, &str)]) -> String {
	let Pairs:Vec<String> =
		Rows.iter().map(|(A, B)| format!("({A:?}, {B:?})")).collect();

	format!(
		"pub const DIGEST:&str = {Digest:?};\n\npub const COUNT:usize = {Count};\n\npub const ALL:&[(&str, &str)] = &[{}];\n",
		Pairs.join(", ")
	)
}

#[test]
fn fold_returns_the_rows_on_matching_count_and_digest() {
	let Digest = Projective::File::Digest_Of("a|b\nc|d");

	let Text = Generated(2, &Digest, &[("a", "b"), ("c", "d")]);

	let (Count, Got, Folded) = Fold_Registry(&Text).expect("folds");

	assert_eq!(Count, 2);

	assert_eq!(Got, Digest);

	assert_eq!(
		Folded,

		vec![
			vec![String::from("a"), String::from("b")],
			vec![String::from("c"), String::from("d")],
		]
	);
}

#[test]
fn fold_refuses_count_digest_and_shape_faults() {
	let Digest = Projective::File::Digest_Of("a|b");

	let Bad_Count = Generated(2, &Digest, &[("a", "b")]);

	assert!(Fold_Registry(&Bad_Count).expect_err("count").contains("COUNT"));

	let Bad_Digest = Generated(1, "0000", &[("a", "b")]);

	assert!(
		Fold_Registry(&Bad_Digest).expect_err("digest").contains("DIGEST")
	);

	assert!(
		Fold_Registry("pub const COUNT:usize = 0;")
			.expect_err("all")
			.contains("ALL")
	);

	assert!(
		Fold_Registry("not rust {")
			.expect_err("parse")
			.contains("does not parse")
	);
}

#[test]
fn settlement_registry_round_trips_through_fold() {
	let One = Projective::File::Digest_Of("a|b\nc|d");

	let Files = vec![(String::from("One.rs"), 2usize, One.clone())];

	let Text = Settlement_Registry(&Files).expect("renders");

	let (Count, _Digest, Rows) = Fold_Registry(&Text).expect("folds");

	assert_eq!(Count, 1);

	assert_eq!(
		Rows,

		vec![vec![String::from("One.rs"), String::from("2"), One]]
	);
}

#[test]
fn settlement_template_names_the_table_and_every_file() {
	let One = Projective::File::Digest_Of("a|b");

	let Files = vec![(String::from("One.rs"), 1usize, One)];

	let Text = Settlement_Template(&Files).expect("renders");

	assert!(Text.contains("Table = Settlement"));

	assert!(Text.contains("One.rs"));

	assert!(Text.contains("1usize"));
}

fn Bad_Render(_Knowledge:&std::path::Path) -> Result<String, String> {
	Err(String::from("boom"))
}

fn Good_Template(_Knowledge:&std::path::Path) -> Result<String, String> {
	Ok(String::from("template"))
}

fn Unfoldable_Render(_Knowledge:&std::path::Path) -> Result<String, String> {
	Ok(String::from("pub const COUNT:usize = 0;"))
}

static Toggle:std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn Alternating_Render(_Knowledge:&std::path::Path) -> Result<String, String> {
	let Step = Toggle.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % 2;

	if Step == 0 {
		Ok(Generated(1, &Projective::File::Digest_Of("a|b"), &[("a", "b")]))
	} else {
		Ok(Generated(1, &Projective::File::Digest_Of("c|d"), &[("c", "d")]))
	}
}

#[test]
fn settle_refuses_a_render_error_with_its_file_name() {
	let mut Directives = Compositional::Build::Build::New();

	let Fault = Constructive::Registry::Settle::Settle(
		&mut Directives,
		std::path::Path::new("missing.redb"),
		None,
		&[("Bad.rs", Bad_Render, Good_Template)],
	)
	.expect_err("a render error refuses");

	assert!(
		Fault.contains("Bad.rs") && Fault.contains("boom"),
		"the refusal names the file and the error: {Fault}"
	);
}

#[test]
fn settle_refuses_a_registry_that_does_not_fold() {
	let mut Directives = Compositional::Build::Build::New();

	let Fault = Constructive::Registry::Settle::Settle(
		&mut Directives,
		std::path::Path::new("missing.redb"),
		None,
		&[("Bad.rs", Unfoldable_Render, Good_Template)],
	)
	.expect_err("an unfolded registry refuses");

	assert!(
		Fault.contains("Bad.rs") && Fault.contains("fold:"),
		"the refusal names the file and the fold fault: {Fault}"
	);
}

#[test]
fn settle_refuses_an_oscillating_registry_set() {
	let mut Directives = Compositional::Build::Build::New();

	let Fault = Constructive::Registry::Settle::Settle(
		&mut Directives,
		std::path::Path::new("missing.redb"),
		None,
		&[("Flip.rs", Alternating_Render, Good_Template)],
	)
	.expect_err("an oscillating set refuses");

	assert!(
		Fault.contains("did not settle in 8 passes"),
		"the refusal names the settlement bound: {Fault}"
	);
}
