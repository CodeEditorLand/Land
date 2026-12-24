//! # Connective::Test::Cfg: cfg set round-trip, queries and capability names
//!
//! ## Contract
//!
//! - `Cfg::Text()`/`Cfg::Parse` MUST round-trip a validated cfg set and
//!   preserve `Has`/`Get` answers.
//! - `Check_Text()` MUST render check lines that `Parse_Check` parses back to
//!   bare flags with the same length.
//! - `Validate()` MUST refuse a flag containing a line break and MUST accept a
//!   clean set (mechanism: `Result`).
//! - `From_Names(<Slice>)` MUST build bare flags and skip the empty name.
//! - `Merge(<Other>)` MUST union flags and let `<Other>` override overlapping
//!   values.
//! - `Names()` MUST be sorted; `Remove(<Name>)` MUST drop only that flag.
//! - `Matches`, `Equals`, `Has`, `Get` and `Len` MUST report presence, value
//!   equality and count as tested; `Digest()` MUST change when a flag is added.
//! - `Capability_Name(<Name>)` MUST prefix `land_cap_`; `Capability_Feature`
//!   MUST convert PascalCase to snake_case; `Capability_Flag` MUST combine
//!   both; `Feature_From_Flag` MUST strip the `land_cap_` prefix and leave a
//!   non-prefixed name unchanged.
//!
//! ## Limits
//!
//! - Only the listed capability names are checked; arbitrary identifiers are
//!   not enumerated.
//! - No Cargo build or environment lookup is performed.
//!
//! Because: capability flags cross the Cargo feature boundary, so their naming
//! helpers are a single shared contract.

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

//! Schema index: declares the test leaves under `Cfg/`; each leaf owns one
//! test.

#[path = "Cfg/Parse.rs"]
pub mod Parse;

#[path = "Cfg/Flags.rs"]
pub mod Flags;

#[path = "Cfg/Capability.rs"]
pub mod Capability;
