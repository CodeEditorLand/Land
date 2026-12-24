//! # LibraryStore::Test::View: incremental view refresh and the safe migration allow-list
//!
//! ## Contract
//!
//! - `View::Reading(<At>, <Table>)` MUST return the views that read `<Table>`.
//! - `View::Refresh(<At>, <ID>)` MUST compute a snapshot with per-read rows and
//!   a 64-character digest, and MUST refuse a view reading an unknown table
//!   naming the read (mechanism: `Result`).
//! - `View::Refresh_For(<At>, <Tables>)` MUST refresh only the views reading
//!   the listed tables.
//! - `Migration::Stored_Schema(<At>, <Projection>)` MUST default to
//!   `Land.Knowledge.View/dev`.
//! - `Migration::Apply` MUST apply only changes accepted by
//!   `Operational::Migration::Safe::Fn`, MUST refuse an unsafe change naming
//!   it, and MUST return `false` when the schema is already current (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `Operational::Migration::Safe::Fn` is sampled over five change names, not
//!   the exhaustive allow-list.
//! - Only the `views` projection and scratch stores are exercised.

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

#[path = "View/reading_returns_the_views_that_read_a_table.rs"]
pub mod reading_returns_the_views_that_read_a_table;

#[path = "View/refresh_computes_a_snapshot_and_refuses_unknown_reads.rs"]
pub mod refresh_computes_a_snapshot_and_refuses_unknown_reads;

#[path = "View/apply_rewrites_only_safe_changes.rs"]
pub mod apply_rewrites_only_safe_changes;

#[path = "View/the_safe_change_allow_list_matches_spacetimedb.rs"]
pub mod the_safe_change_allow_list_matches_spacetimedb;
