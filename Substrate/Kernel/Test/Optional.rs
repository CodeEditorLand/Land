//! # Kernel::Test::Optional: empty/full optional round-trips, mapping and take
//!
//! ## Contract
//!
//! - `Optional::Empty()` MUST report `Is_Empty()` true and `Get()` `None`.
//! - `Optional::Full(<Value>)` MUST report `Is_Empty()` false and `Get()`
//!   `Some(&<Value>)`.
//! - `Optional::New(None)` MUST equal `Optional::Empty()`;
//!   `Optional::New(Some(<Value>))` MUST equal `Optional::Full(<Value>)`.
//! - `Take()` MUST consume the value: `Full(<Value>).Take()` returns
//!   `Some(<Value>)` and `Empty.Take()` returns `None`.
//! - `Map(<Fn>)` MUST leave `Empty` unchanged and MUST apply `<Fn>` to a `Full`
//!   value.
//!
//! ## Limits
//!
//! - Tests only `u8` and `String` payloads; it does not cover optionals of
//!   other types or concurrent access.
//!
//! Because: the optional's four constructors and transformations are checked
//! against the same values the production type admits.
//!
//! Schema index: declares the test leaves under `Optional/`; each leaf owns
//! one test.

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

#[path = "Optional/Empty_And_Full_Round_Trip.rs"]
pub mod Empty_And_Full_Round_Trip;

#[path = "Optional/Map_Keeps_Empty_And_Changes_Full.rs"]
pub mod Map_Keeps_Empty_And_Changes_Full;

#[path = "Optional/New_Maps_Option.rs"]
pub mod New_Maps_Option;

#[path = "Optional/Take_Consumes_The_Value.rs"]
pub mod Take_Consumes_The_Value;
