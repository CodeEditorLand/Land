//! # LibraryStore::Test::Column: typed columns derived from schema property signatures
//!
//! ## Contract
//!
//! - `Column::Derive(<Store>) -> Result` MUST create one column per property
//!   member, skipping method members, and MUST read `Type` and `Default` from
//!   the signature (`readonly line: number;` yields type `number`; `wrap?:
//!   boolean = false;` yields type `boolean` and default `false`).
//! - `Column::Write(<Store>, <Rows>)` MUST persist the rows and return the
//!   count.
//! - `Column::Columns(<Store>, <Table>)` MUST return the stored columns in name
//!   order.
//! - `Column::Indexes(<Store>)` MUST fold `Primary` flags into a
//!   `<Table>/Primary` index listing the primary column names.
//! - `Derive` MUST deduplicate columns by table and name across two schemas of
//!   the same name (mechanism: keyed map).
//!
//! ## Limits
//!
//! - Parses only simple `name: type` and `name?: type = default` signatures;
//!   unions and generics are not covered.
//! - Scratch files are removed at the end of each test.
//!
//! Because: column derivation is the schema-to-table projection other store
//! queries read.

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

#[path = "Column/derive_reads_property_signatures_and_indexes_fold_flags.rs"]
pub mod derive_reads_property_signatures_and_indexes_fold_flags;

#[path = "Column/derive_dedupes_columns_across_two_schemas_of_one_name.rs"]
pub mod derive_dedupes_columns_across_two_schemas_of_one_name;
