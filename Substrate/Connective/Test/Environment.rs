//! # Connective::Test::Environment: manifest version, prewarm rows and env
//! resolution
//!
//! ## Contract
//!
//! - `Manifest_Version(<Text>)` MUST return the `[package]`
//!   `version` value and MUST refuse missing versions or invalid TOML
//!   (mechanism: `Result`).
//! - `Prewarm_Rows(<Map>, <Discovered>)` MUST emit only discovered keys and the
//!   named prewarm keys, sorted; `Prewarm_Text` MUST contain a `pub const ALL`
//!   declaration.
//! - `Emit_Tier_Features(<Build>, <Map>, <Declared>)` MUST add a `feature` cfg
//!   line only for declared tiers that are enabled; an undeclared tier MUST add
//!   nothing.
//! - `Resolve_Map(<Root>, <Release>, <Probe>)` MUST read `.env.Land`, merge a
//!   `.env.Land.<Tier>` overlay, strip `export` and quotes, ignore comments,
//!   and MUST refuse `$` expansion (mechanism: `Result`).
//! - The strict resolver MUST return `Ok` for a valid temporary root and `Err`
//!   once an overlay contains a `$` reference.
//!
//! ## Limits
//!
//! - Uses a temporary directory under the system temp path and removes it at
//!   the end of the successful case; a failed assertion leaves it behind.
//! - Only the listed tier names and env files are covered; arbitrary `.env`
//!   syntax is not tested.
//!
//! Because: `.env.Land*` is the configuration boundary and `$` expansion is
//! deliberately refused rather than evaluated.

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

//! Schema index: declares the test leaves under `Environment/`; each leaf owns one test.

#[path = "Environment/Manifest_Version_Reads_Package_Version.rs"]
pub mod Manifest_Version_Reads_Package_Version;

#[path = "Environment/Prewarm_Rows_Include_Discovered_And_Named_Keys.rs"]
pub mod Prewarm_Rows_Include_Discovered_And_Named_Keys;

#[path = "Environment/Emit_Tier_Features_Adds_Declared_Features_Only.rs"]
pub mod Emit_Tier_Features_Adds_Declared_Features_Only;

#[path = "Environment/Resolve_Map_Strict_Merges_Overlays_And_Refuses_Expansion.rs"]
pub mod Resolve_Map_Strict_Merges_Overlays_And_Refuses_Expansion;

#[path = "Environment/Support.rs"]
pub mod Support;
