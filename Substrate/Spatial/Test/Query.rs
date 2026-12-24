//! # Spatial::Test::Query: subtree, linked, lookup and range queries
//!
//! ## Contract
//!
//! - `In`/`In_Path` MUST keep rows whose deepest path cell parses and lies
//!   inside the query cell, including `>`-joined paths, and exclude bad paths.
//! - `Linked_In` MUST follow target rows the same way.
//! - `Lookup` MUST return the first matching key's value.
//! - `Cells_In`/`Cells_In_Path` MUST derive the range and call the reader once.
//!
//! ## Limits
//!
//! - Synthetic rows and one range closure; no store files.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Query/`; each leaf owns one
//! test.

#[path = "Query/In_Selects_Subtree_Rows_And_Skips_Bad_Paths.rs"]
pub mod In_Selects_Subtree_Rows_And_Skips_Bad_Paths;

#[path = "Query/In_Path_Derives_The_Query_Cell_And_Refuses_Deep_Paths.rs"]
pub mod In_Path_Derives_The_Query_Cell_And_Refuses_Deep_Paths;

#[path = "Query/Linked_In_Follows_Target_Paths.rs"]
pub mod Linked_In_Follows_Target_Paths;

#[path = "Query/Lookup_Returns_The_First_Matching_Value.rs"]
pub mod Lookup_Returns_The_First_Matching_Value;

#[path = "Query/Cells_In_And_Cells_In_Path_Derive_The_Range_Once.rs"]
pub mod Cells_In_And_Cells_In_Path_Derive_The_Range_Once;

#[path = "Query/Support.rs"]
pub mod Support;
