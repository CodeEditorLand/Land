//! # Composite::Test::Catalogue: catalogue, material, assembly, coordinate,
//! seal, delta, predicate and level tests
//!
//! ## Contract
//!
//! - `Catalogue::Validate::Fn()` MUST succeed; `Catalogue::Lookup::Count::Fn()`
//!   MUST be 48 and `Catalogue::Lookup::All_Addresses::Fn()` MUST hold 48
//!   unique addresses.
//! - Every `Division` MUST expose 4 operations and 4 addresses; `Has`,
//!   `Address` and `Resolve` MUST agree on those addresses and MUST refuse
//!   unknown or malformed ones with `None`/`false` (mechanism:
//!   `Option`/`bool`).
//! - `Material::Check::Fn()` MUST refuse an empty name, operation, input or output
//!   and an operation outside its division (mechanism: `Result`);
//!   `Material::Text::Fn()` and `Material::Parse::Fn()` MUST round-trip.
//! - `Assembly::Check()` MUST refuse an empty name or empty assembly and MUST
//!   refuse duplicate materials, assemblies, requires or provides (mechanism:
//!   `Result`); `Normalise()` MUST sort every list and keep the digest stable.
//! - `Coordinate::Validate::Fn()` MUST refuse empty segments, embedded slashes
//!   and line breaks (mechanism: `Result`); `Coordinate::Parent::Fn()` MUST be
//!   `None` at the root.
//! - `Seal::Digest_Of::Fn(<Text>) -> <Digest>` MUST return a 64-character
//!   lowercase hex string; `Verify` MUST accept only the matching digest.
//! - `Delta::Between(<Before>, <After>)` MUST report `Unchanged` when equal and
//!   `Replaced` otherwise; `Reverse()` MUST swap the direction.
//! - `Predicate::Matches` MUST compose `All`, `Any` and `Not` with the empty
//!   `All` true and the empty `Any` false.
//! - `Level::All()` MUST list 5 levels, `Depth()` MUST decrease from `Products`
//!   to `Composite`, and `Parse(<Name>)` MUST invert `Name()`.
//!
//! ## Limits
//!
//! - Covers only the catalogue vocabulary in this crate; provider
//!   qualification, native traits and address collection live in `Round.rs`.
//! - Assertions are value checks on fixed inputs; they do not exhaustively
//!   enumerate arbitrary strings or digests.
//! - No test opens a store or performs I/O.
//!
//! Because: the catalogue is the contract every provider and assembly resolves
//! against, so its shape and refusals are pinned at the boundary.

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

//! Schema index: declares the test leaves under `Catalogue/`; each leaf owns
//! one test.

#[path = "Catalogue/Catalogue.rs"]
pub mod Catalogue;

#[path = "Catalogue/Material.rs"]
pub mod Material;

#[path = "Catalogue/Coordinate.rs"]
pub mod Coordinate;

#[path = "Catalogue/Vocabulary.rs"]
pub mod Vocabulary;
