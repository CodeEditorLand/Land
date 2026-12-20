//! # Tabular::Test::Template: Tabular's local lexeme names only `S`
//!
//! ## Contract
//!
//! - `Source/Template.rs` MUST declare only the local lexeme `S` over
//!   `Lexeme::L`; it MUST NOT declare crate-specific atoms or shapes.
//! - `S!(...)` resolves the shared Factory shapes; the library unit test in
//!   `Source/Template.rs` expands one shared shape through `S!`.
//!
//! ## Limits
//!
//! - This file is a source gate over `Source/Template.rs`; the expansion
//!   behaviour itself is exercised by the crate's unit test because the local
//!   macro is not exported to integration tests.
//!
//! Because: a local shape or atom would fork the shared lexicon, so the
//! declaration is pinned to the single `local S` line.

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

use std::path::Path;

#[test]
fn Template_Declares_Only_The_Local_S_Lexeme() {
	let At = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Source")
		.join("Template.rs");

	let Source = std::fs::read_to_string(&At).expect("read Template.rs");

	let Code:Vec<&str> = Source
		.lines()
		.map(str::trim)
		.filter(|Each| !Each.is_empty() && !Each.starts_with("//"))
		.collect();

	assert_eq!(
		Code,
		vec!["use Lexeme::L;", "L! {", "local S", "}"],
		"Template.rs must declare only the local S lexeme"
	);

	for Line in &Code {
		assert!(!Line.contains("shape "), "crate-specific shape: {Line}");

		assert!(!Line.contains("atom "), "crate-specific atom: {Line}");
	}
}
