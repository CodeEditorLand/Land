//! # LibraryStore::Test::Model: the requirements projection and markdown model rendering
//!
//! ## Contract
//!
//! - `Model::Family` MUST render a JSON cell containing spaces as inline code;
//!   `Model::Render` MUST escape HTML in plain cells, preserve comments, and
//!   break key chords into indented code spans.
//! - `Manifest::Verify` MUST report forbidden and missing included entries by
//!   name and pass a clean binary, including tokens that span a streaming chunk
//!   boundary in a large binary.
//! - `Env::Derive` and `Env::Read_Keys` MUST stream large sources and `.env`
//!   files, and skip a file whose UTF-8 read fails whole.
//! - The generated requirements projection, the Store source domain-name scan
//!   (`store-domain-names`) and the Tabular template lexeme gate
//!   (`tabular-template-lexeme`) are owned by Maintain Validate, not by ad-hoc
//!   source-text tests here.
//!
//! ## Limits
//!
//! - Model rendering assertions are pure; store-dependent checks live with the
//!   owning Store tests.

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

mod Support;

#[path = "Model/a_json_cell_with_spaces_renders_as_inline_code.rs"]
pub mod a_json_cell_with_spaces_renders_as_inline_code;

#[path = "Model/a_plain_cell_escapes_html_and_when_keeps_comments.rs"]
pub mod a_plain_cell_escapes_html_and_when_keeps_comments;

#[path = "Model/a_key_chord_is_broken_and_indented.rs"]
pub mod a_key_chord_is_broken_and_indented;

#[path = "Model/manifest_verify_names_leaks.rs"]
pub mod manifest_verify_names_leaks;

#[path = "Model/manifest_verify_streams_large_binary.rs"]
pub mod manifest_verify_streams_large_binary;

#[path = "Model/env_derive_streams_large_sources_and_skips_invalid.rs"]
pub mod env_derive_streams_large_sources_and_skips_invalid;
