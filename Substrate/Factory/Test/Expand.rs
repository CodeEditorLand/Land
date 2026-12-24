//! # Factory expansion tests: report, provider, expand, tree and global cache
//!
//! ## Contract
//!
//! - Tests MUST cover `Report`, `Provider`, `Expand::Entry::Fn`/
//!   `WithProvider::Fn`, `Tree::Out::Fn` and `Global`: record round-trip,
//!   malformed refusal, Connective digest delegation, provider defaults/errors,
//!   mirrored tree plus `Report.tsv`, and once-per-thread table.
//! - `Test/Library.rs` MUST pin token output; these pin surrounding contracts.
//!
//! ## Limits
//!
//! - Integration coverage only; no production code.
//! - Records render and parse byte for byte.
//!
//! Schema index: declares the category modules `Entry`, `Global`, `Provider`,
//! `Report` and `Tree`, and the shared `Support` fixture; each leaf owns one
//! test.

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

#[path = "Expand/Entry.rs"]
pub mod Entry;

#[path = "Expand/Global.rs"]
pub mod Global;

#[path = "Expand/Provider.rs"]
pub mod Provider;

#[path = "Expand/Report.rs"]
pub mod Report;

#[path = "Expand/Tree.rs"]
pub mod Tree;

mod Support;
