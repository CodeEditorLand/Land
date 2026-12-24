//! # Tabular::Test::Table: the closed set of record tables
//!
//! ## Contract
//!
//! - Every table MUST be a `TableDefinition<'static, &'static str, &'static
//!   [u8]>` whose name is a non-empty compile-time constant matching the
//!   constant's identifier.
//! - Table names MUST be unique across the closed set.
//! - `Foundation::Identity::MetadataKey::Const` and
//!   `Foundation::Identity::ClockKey::Const` MUST name the keys those
//!   singletons use, and `Metadata_For::Fn(<Projection>)` MUST produce a
//!   distinct metadata key per projection.
//!
//! ## Limits
//!
//! - Covers the definition constants and metadata key helpers only; stored row
//!   encoding and migration behaviour are not exercised.
//! - The uniqueness gate is a runtime check over the declared list, not a
//!   compile-time duplicate-name check.
//!
//! Because: a renamed or duplicated table silently changes the stored format,
//! so the closed set is pinned by one explicit list.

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

//! Schema index: declares the test leaves under `Table/`; each leaf owns one
//! test.
#[path = "Table/Every_Table_Is_Typed_Named_And_Unique.rs"]
pub mod Every_Table_Is_Typed_Named_And_Unique;

#[path = "Table/Metadata_And_Clock_Keys_Name_Their_Singleton_Tables.rs"]
pub mod Metadata_And_Clock_Keys_Name_Their_Singleton_Tables;

#[path = "Table/Metadata_For_Is_Distinct_Per_Projection.rs"]
pub mod Metadata_For_Is_Distinct_Per_Projection;
