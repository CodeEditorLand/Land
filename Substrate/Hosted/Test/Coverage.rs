//! # Hosted::Test::Coverage: Coverage.json observed-surface loading
//!
//! ## Contract
//!
//! - `Coverage::Observed::Fn` MUST extract the top-level `observed` string
//!   array leniently, ignoring non-strings, empty names and non-canonical bare
//!   names and sorting the result.
//! - `Coverage::Canonical::Fn` MUST accept only names containing `/`.
//! - `Coverage::ReadObserved::Fn` MUST read and parse a coverage file and
//!   refuse unreadable or malformed files (mechanism: `Result`).
//! - `Coverage::ObservedIn::Fn` MUST read `<Dir>/Coverage.json` before
//!   `<Dir>/Target/Coverage.json` and yield an empty set when neither exists.
//!
//! ## Limits
//!
//! - Uses a temporary directory keyed by process id and removes it at the end;
//!   a panic leaves it behind.
//! - Does not cover route/gap keys or concurrent writers.
//!
//! Schema index: declares the test leaves
//! `Observed_Reads_Top_Level_Array_And_Refuses_Malformed` and
//! `Observed_In_Prefers_Root_Then_Target_Then_Empty`, and the shared `Support`
//! fixture; each leaf owns one test.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "Coverage/Observed_Reads_Top_Level_Array_And_Refuses_Malformed.rs"]
pub mod Observed_Reads_Top_Level_Array_And_Refuses_Malformed;

#[path = "Coverage/Observed_In_Prefers_Root_Then_Target_Then_Empty.rs"]
pub mod Observed_In_Prefers_Root_Then_Target_Then_Empty;

mod Support;
