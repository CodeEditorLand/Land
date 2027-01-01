//! # Composite::Test::Round: material, assembly and provider round-trips
//!
//! ## Contract
//!
//! - `Material::Parse::Fn(&<Text>)` MUST reproduce the material and its digest.
//! - `Assembly::Parse(&<Normalised>)` MUST reproduce the assembly and its
//!   digest; `From_Materials` MUST populate name, materials, requires and
//!   provides and pass `Check()`.
//! - `Qualification::Parse(&<Text>)` and `Provider::Parse(&<Text>)` MUST
//!   round-trip and keep the digest; `Providers_Qualified` MUST refuse a
//!   duplicate provider (mechanism: `Result`).
//! - `Seal::Canonical::Fn(<Text>)` MUST collapse tabs and newlines to single
//!   spaces; `Digest_Of` MUST verify only against the same text.
//! - `Coordinate::Parse::Fn("/Core/")` MUST strip surrounding slashes, and
//!   `Coordinate::Join::Fn(<Segment>)` MUST append one segment.
//! - `Delta::Between` MUST report `Unchanged`/`Changed` and `Reverse()` MUST
//!   invert it; predicates MUST compose.
//! - `Catalogue` MUST resolve all 48 addresses, and `Division::From_Number`
//!   MUST return `Some` for `"03"` and `None` for `"99"` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Covers only the fixed inputs named in each test; no property-based
//!   enumeration of arbitrary strings or coordinates.
//! - No store, filesystem or network access.
//!
//! Because: text forms are the interchange contract between providers and
//! assemblies, so parse/render symmetry is the subject.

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

//! Schema index: declares the test leaves under `Round/`; each leaf owns one
//! test.

#[path = "Round/Round.rs"]
pub mod Round;

#[path = "Round/Provider.rs"]
pub mod Provider;
