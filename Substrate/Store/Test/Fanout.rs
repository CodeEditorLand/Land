//! # LibraryStore::Test::Fanout: a write-set fans out to the views and hooks that react
//!
//! ## Contract
//!
//! - `Fanout::Plan(<At>, <Tables>)` MUST return the view ids reading any listed
//!   table and the hook ids attached to any listed table.
//! - `Fanout::Last_Written(<At>)` MUST return the tables in the last commitlog
//!   write-set, and `Fanout::Last(<At>)` MUST expose the same set in its
//!   `Table` field.
//! - Refuses a plan or lookup when the store cannot be read (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Covers one view and one hook on `Host_Entry`; ordering and multi-table
//!   fanout beyond the asserted vectors are not tested.
//! - Does not execute reducers or refresh views; it only inspects the planned
//!   ids.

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

#[path = "Fanout/a_write_set_fans_out_to_views_and_hooks.rs"]
pub mod a_write_set_fans_out_to_views_and_hooks;

#[path = "Fanout/last_written_reads_the_commitlog_write_set.rs"]
pub mod last_written_reads_the_commitlog_write_set;
