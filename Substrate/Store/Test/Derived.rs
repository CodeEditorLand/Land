//! # LibraryStore::Test::Derived: typed derived-knowledge rows round-trip through redb
//!
//! ## Contract
//!
//! - `Publish::Fn` MUST replace each kind present and write its schema
//!   metadata; `Read::Fn`/`Read::All::Fn`/`View::Fn` MUST return the same typed
//!   rows, sorted by key, and `View::Index` MUST index scalars and text-list
//!   items.
//! - `Replace::Fn` MUST remove stale keys of a kind and accept an empty set;
//!   duplicate keys, cross-kind rows and invalid rows MUST be refused.
//! - `Codec::Decode` MUST refuse bad magic, unknown tags, truncation, trailing
//!   bytes and invalid UTF-8; a metadata schema mismatch or missing metadata
//!   with rows MUST be refused.
//! - `View::From_Rows` MUST build the same BTreeMap view without redb.
//!
//! ## Limits
//!
//! - Scratch stores only; no concurrent writer or cross-process lock coverage.
//! - Every leaf removes its scratch store before returning.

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

#[path = "Derived/roundtrip.rs"]
pub mod roundtrip;

#[path = "Derived/replaces_and_refuses.rs"]
pub mod replaces_and_refuses;

#[path = "Derived/refuses_invalid_rows.rs"]
pub mod refuses_invalid_rows;

#[path = "Derived/view_builds_in_memory.rs"]
pub mod view_builds_in_memory;
