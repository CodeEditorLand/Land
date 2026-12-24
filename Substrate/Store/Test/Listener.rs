//! # LibraryStore::Test::Listener: one bundled update per commit that touches a watched table
//!
//! ## Contract
//!
//! - `Listener::Batch(<At>, <Cursor>)` MUST return one update per commit
//!   touching a watched table, bundle every listener on those tables in that
//!   update, and resume after `<Cursor>`.
//! - `Listener::Rows(<At>, <Listener>)` MUST evaluate the listener's query and
//!   apply matching table filters; it MUST refuse an unknown listener by name
//!   (mechanism: `Result`).
//! - `Listener::Deltas(<At>, <Cursor>)` MUST report the keys inserted and
//!   deleted per commit and resume after `<Cursor>`.
//! - A commit touching no watched table MUST yield no batch update.
//!
//! ## Limits
//!
//! - Only `Host_Entry` listeners and a `Host=Tauri` filter are exercised;
//!   multi-table commits and delta ordering across tables are not covered.
//! - Error text is checked only for containing the listener id.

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

#[path = "Listener/a_commit_bundles_every_listener_on_its_tables.rs"]
pub mod a_commit_bundles_every_listener_on_its_tables;

#[path = "Listener/rows_evaluates_the_listeners_query.rs"]
pub mod rows_evaluates_the_listeners_query;

#[path = "Listener/filters_restrict_the_listeners_rows.rs"]
pub mod filters_restrict_the_listeners_rows;

#[path = "Listener/deltas_name_the_keys_added_and_removed_per_commit.rs"]
pub mod deltas_name_the_keys_added_and_removed_per_commit;

#[path = "Listener/a_commit_touching_no_watched_table_yields_no_update.rs"]
pub mod a_commit_touching_no_watched_table_yields_no_update;
