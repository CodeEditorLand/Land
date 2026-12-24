//! # Kernel::Test::Container: empty/full container round-trips, mapping and take
//!
//! ## Contract
//!
//! - `Container::Empty()` MUST report `Is_Empty()` true and `Get()` `None`.
//! - `Container::Full(<Value>)` MUST report `Is_Empty()` false and `Get()`
//!   `Some(&<Value>)`.
//! - `Container::New(None)` MUST equal `Container::Empty()`;
//!   `Container::New(Some(<Value>))` MUST equal `Container::Full(<Value>)`.
//! - `Take()` MUST consume the value: `Full(<Value>).Take()` returns
//!   `Some(<Value>)` and `Empty.Take()` returns `None`.
//! - `Map(<Fn>)` MUST leave `Empty` unchanged and MUST apply `<Fn>` to a `Full`
//!   value.
//!
//! ## Limits
//!
//! - Tests only `u8` and `String` payloads; it does not cover containers of
//!   other types or concurrent access.
//!
//! Because: the container's four constructors and transformations are checked
//! against the same values the production type admits.
//!
//! Schema index: declares the test leaves under `Container/`; each leaf owns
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

#[path = "Container/Empty_And_Full_Round_Trip.rs"]
pub mod Empty_And_Full_Round_Trip;

#[path = "Container/Map_Keeps_Empty_And_Changes_Full.rs"]
pub mod Map_Keeps_Empty_And_Changes_Full;

#[path = "Container/New_Maps_Option.rs"]
pub mod New_Maps_Option;

#[path = "Container/Take_Consumes_The_Value.rs"]
pub mod Take_Consumes_The_Value;
