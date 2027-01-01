//! # Composite: the pure material layer (M0)
//!
//! ## Contract
//!
//! - Pure, domain-neutral materials: no I/O, product names or Element imports.
//! - `Foundation::Seal::Digest_Of::Fn(<Text>) -> <Digest>`: SHA-256 of UTF-8
//!   `<Text>`, 64 lowercase hex chars.
//! - `Foundation::Seal::Canonical::Fn(<Text>) -> <Text>`: tabs, newlines and
//!   carriage returns MUST become spaces.
//! - `Foundation::Seal::Verify::Fn(<Text>, <Digest>) -> bool`: true iff
//!   `Digest_Of(<Text>) == <Digest>`.
//! - `Foundation::Coordinate::Coordinate::Struct::Parse(<Path>)` MUST split on
//!   `/` and drop empty segments;
//!   `Foundation::Coordinate::Coordinate::Struct::Validate()` MUST refuse a
//!   path with an empty or non-canonical segment.
//! - `Vocabulary::Catalogue::Division::CatalogueDivision::All()` MUST return
//!   the 12 Divisions x 4 Operations catalogue in declaration order.
//!
//! ## Limits
//!
//! - M0 has no I/O, clock, random source or environment read.
//! - Digests hash canonical text only; callers MUST canonicalise where
//!   whitespace matters.
//! - The catalogue is declaration data; it does not execute an Operation.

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

pub mod Carrier;

pub mod Material;

pub mod Vocabulary;

pub mod Structure;

pub mod Foundation;
