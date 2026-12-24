//! # LibraryStore::Test::Seal: digest convention, required fields, closed sets and row lookup
//!
//! ## Contract
//!
//! - `Operational::Seal::Digest::Fn(<Parts>)` MUST join the parts with `|` and
//!   equal `Model::Digest_Of` over the same joined text.
//! - `Operational::Seal::Require::Fn(<Subject>, <Fields>)` MUST refuse an empty
//!   field naming `<Subject>` and the missing field (mechanism: `Result`).
//! - `Operational::Seal::One_Of::Fn(<Subject>, <ID>, <Field>, <Value>,
//!   <Allowed>)` MUST refuse a value outside the set naming the field and value
//!   (mechanism: `Result`).
//! - `Operational::Seal::Sealed::Fn(<Subject>, <ID>, <Stored>, <Computed>)`
//!   MUST refuse a mismatch naming both digests (mechanism: `Result`).
//! - `Seal::Known(<At>, <Table>, <ID>)` MUST return whether the row exists.
//! - Source scans MUST find no hand-rolled seal checks in `Source` and no
//!   hand-rolled temp dirs in `Test` outside `Support`.
//!
//! ## Limits
//!
//! - The source scans inspect only top-level `.rs` entries of `Source`/`Test`,
//!   not subdirectories, and skip `Seal.rs`/`Emit.rs`/`Support.rs`.
//! - `Known` is checked on one mechanism row and an empty path.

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

#[path = "Seal/Digest_Joins_The_Parts_With_A_Pipe.rs"]
pub mod Digest_Joins_The_Parts_With_A_Pipe;

#[path = "Seal/Require_Names_The_Missing_Field.rs"]
pub mod Require_Names_The_Missing_Field;

#[path = "Seal/One_Of_Refuses_A_Value_Outside_The_Set.rs"]
pub mod One_Of_Refuses_A_Value_Outside_The_Set;

#[path = "Seal/Sealed_Compares_Stored_And_Computed.rs"]
pub mod Sealed_Compares_Stored_And_Computed;

#[path = "Seal/Known_Reads_A_Written_Row_And_False_When_Absent.rs"]
pub mod Known_Reads_A_Written_Row_And_False_When_Absent;

#[path = "Seal/No_Hand_Seal_In_Store_Source.rs"]
pub mod No_Hand_Seal_In_Store_Source;

#[path = "Seal/No_Hand_Scratch_In_Store_Tests.rs"]
pub mod No_Hand_Scratch_In_Store_Tests;
