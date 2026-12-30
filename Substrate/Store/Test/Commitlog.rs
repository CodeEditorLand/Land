//! # LibraryStore::Test::Commitlog: committed writes append a row, rollbacks do not
//!
//! ## Contract
//!
//! - A committed `HostEntry::Write` MUST append exactly one `Commitlog` row
//!   with `Seq` 1 and a write-set entry starting with `Host_Entry:1`.
//! - `Fanout::Changes_Of(<Writes>)` MUST report one change for table
//!   `Host_Entry` with the added key `Tauri/a`.
//! - A rolled-back transaction (a failing hook) MUST leave the commitlog length
//!   unchanged (mechanism: `Result` error from the write).
//! - An identical row rewrite MUST write no row and keep the canonical table
//!   digest, while a changed row is inserted, a stale row is removed and the
//!   commitlog write set still records the full logical replacement.
//! - `Write_Diagnostics` MUST replace only changed or removed diagnostic rows;
//!   an unchanged rewrite MUST write zero rows.
//! - Incremental family and derived publishes MUST end with the same rows,
//!   canonical digests and metadata bytes as a full publish of the final set
//!   (present, identical, added, changed, removed and empty cases), and the
//!   commitlog write set MUST keep the full logical replacement.
//! - `Family::Snapshot` MUST answer the same digest, count, keys and stored
//!   digest as the table reads, while `Count_Rows`, `Read_Keys` and `Read_Row`
//!   read without decoding the whole table.
//!
//! ## Limits
//!
//! - Covers one table and one failing hook; it does not test sequence numbers
//!   beyond 1 or concurrent writers.
//! - Scratch files are removed at the end of each test.
//!
//! Because: the commitlog is the append-only record of committed writes, so
//! rollback must not touch it.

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

#[path = "Commitlog/a_committed_write_appends_a_commitlog_row.rs"]
pub mod a_committed_write_appends_a_commitlog_row;

#[path = "Commitlog/a_rolled_back_transaction_leaves_no_commitlog_row.rs"]
pub mod a_rolled_back_transaction_leaves_no_commitlog_row;

#[path = "Commitlog/rewriting_rows_writes_only_changed_rows.rs"]
pub mod rewriting_rows_writes_only_changed_rows;

#[path = "Commitlog/snapshot_matches_table_reads.rs"]
pub mod snapshot_matches_table_reads;

#[path = "Commitlog/diagnostics_rewrite_writes_only_changed_rows.rs"]
pub mod diagnostics_rewrite_writes_only_changed_rows;

#[path = "Commitlog/incremental_publish_equals_full_publish.rs"]
pub mod incremental_publish_equals_full_publish;
