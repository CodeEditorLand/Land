//! # Composite::Test::Closure: dependency and catalogue closure gate
//!
//! ## Contract
//!
//! - `Catalogue::Validate::Fn()` MUST accept the catalogue shape (unique
//!   addresses, every Division owns its Operations).
//! - Every address reported by `Lookup::All_Addresses::Fn()` MUST be present in
//!   `Lookup::Has::Fn`, MUST resolve through `Lookup::Resolve::Fn` to the
//!   Division and Operation that built it, and MUST rebuild identically through
//!   `Lookup::Address::Fn`.
//! - `Lookup::Resolve::Fn` MUST refuse malformed and unknown addresses
//!   (absence law: no silent fallback).
//!
//! ## Limits
//!
//! - Pure catalogue algebra; no filesystem, manifest or generation input.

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

//! Schema index: declares the test leaves under `Closure/`; each leaf owns one
//! test.

#[path = "Closure/Catalogue_Is_Valid_And_Complete.rs"]
pub mod Catalogue_Is_Valid_And_Complete;
