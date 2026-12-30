//! # LibraryStore::Test::Model: the requirements projection and markdown model rendering
//!
//! ## Contract
//!
//! - Store `Source` code MUST NOT contain the domain names `createDecorator` or
//!   `registerChannel` outside comments.
//! - `Model::Requirement(<Element>, <Revision>, <Records>)` MUST equal the
//!   rendered `Requirement.md`, and `Model::Gate` MUST accept only a file whose
//!   content matches the computed text (mechanism: `Result`).
//! - `Model::Family` MUST render a JSON cell containing spaces as inline code;
//!   `Model::Render` MUST escape HTML in plain cells, preserve comments, and
//!   break key chords into indented code spans.
//! - `Manifest::Verify` MUST report forbidden and missing included entries by
//!   name and pass a clean binary, including tokens that span a streaming
//!   chunk boundary in a large binary.
//! - `Env::Derive` and `Env::Read_Keys` MUST stream large sources and `.env`
//!   files, and skip a file whose UTF-8 read fails whole.
//! - When `Target/Knowledge.redb` exists, the store's projections, checks and
//!   replay MUST be current and checks MUST pass; otherwise those assertions
//!   are skipped. This gate is ignored as a historical check; Water is a
//!   retired research archive excluded from the root Cargo workspace.
//!
//! ## Limits
//!
//! - Most store-dependent assertions return early when `Target/Knowledge.redb`
//!   is absent, and the test writes `.md` projection files into the crate
//!   directory when it is present.
//! - The source scan reads only top-level `.rs` files in `Source` and skips
//!   comments.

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

#[path = "Model/no_domain_names_in_store_source.rs"]
pub mod no_domain_names_in_store_source;

#[path = "Model/the_store_requirements_projection_is_current.rs"]
pub mod the_store_requirements_projection_is_current;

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
