//! # Tabular::Test::Address: artefact addresses under the Land root
//!
//! ## Contract
//!
//! - `Address::Root::Fn(<Store>)` MUST return the nearest ancestor holding
//!   `Element` and `Substrate`; outside the workspace it MUST fall back to the
//!   store's parent directory.
//! - `Address::Resolve::Fn(<Store>, <At>)` MUST return the normalised absolute
//!   path and repo-relative `/` text, resolving a relative address against the
//!   Land root, and MUST refuse an empty address, the root itself, or a path
//!   outside the root (mechanism: `Result`).
//! - `Address::Locate::Fn(<Store>, <Relative>)` MUST return the path under the
//!   Land root and MUST refuse an empty, absolute, parent-traversing or
//!   root-naming stored address (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses a temporary directory keyed by process id and removes it at the end;
//!   a panic leaves it behind.
//! - Exercises only lexical paths that exist as directories; symlink and
//!   permission cases are not covered.
//!
//! Because: `Resolve` and `Locate` are the two halves of one stored-address
//! convention, so they are pinned together.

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

//! Schema index: declares the test leaves under `Address/`; each leaf owns one
//! test.

#[path = "Address/Root_Finds_Nearest_Land_Ancestor_And_Falls_Back_Outside.rs"]
pub mod Root_Finds_Nearest_Land_Ancestor_And_Falls_Back_Outside;

#[path = "Address/Resolve_Returns_Absolute_And_Relative_And_Resolves_Against_Root.rs"]
pub mod Resolve_Returns_Absolute_And_Relative_And_Resolves_Against_Root;

#[path = "Address/Resolve_Refuses_Empty_Root_And_Outside_Addresses.rs"]
pub mod Resolve_Refuses_Empty_Root_And_Outside_Addresses;

#[path = "Address/Locate_Reverses_Resolve_And_Refuses_Untrusted_Stored_Addresses.rs"]
pub mod Locate_Reverses_Resolve_And_Refuses_Untrusted_Stored_Addresses;

#[path = "Address/Support.rs"]
pub mod Support;
