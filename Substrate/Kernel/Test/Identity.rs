//! # Kernel::Test::Identity: digests, canonical text and validation faults
//!
//! ## Contract
//!
//! - `Identity::DigestOf::Fn(<Text>)` MUST be deterministic and a 64-character
//!   lowercase hex string.
//! - `Identity::DigestParts::Fn(<Parts>)` MUST join parts with `|` and digest
//!   that text.
//! - `Identity::Canonical::Fn(<Text>)` MUST fold tabs, newlines and carriage
//!   returns to single spaces.
//! - `Identity::Verify::Fn(<Text>, &<Digest>)` MUST accept only the matching
//!   digest.
//! - `Identity::Require::Fn(<Subject>, <Fields>)` MUST refuse a missing or
//!   empty field naming that field (mechanism: `Result`).
//! - `Identity::OneOf::Fn(<Subject>, <ID>, <Field>, <Value>, <Allowed>)` MUST
//!   refuse a value outside the allowed set, naming `<Field>` (mechanism:
//!   `Result`).
//! - `Identity::Sealed::Fn(<Subject>, <ID>, <Stored>, <Computed>)` MUST refuse
//!   a digest mismatch, naming the stored and computed digests (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Covers only the four validation helpers and sample inputs; it does not
//!   test hash collision behaviour or arbitrary field sets.
//!
//! Because: error text is asserted by callers, so the field names and digest
//! wording are part of the contract.
//!
//! Schema index: declares the test leaves under `Identity/`; each leaf owns one
//! test.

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

#[path = "Identity/Canonical_Folds_Whitespace.rs"]
pub mod Canonical_Folds_Whitespace;

#[path = "Identity/Digest_Is_Deterministic_Lowercase_Hex.rs"]
pub mod Digest_Is_Deterministic_Lowercase_Hex;

#[path = "Identity/Digest_Joins_Parts_With_Pipe.rs"]
pub mod Digest_Joins_Parts_With_Pipe;

#[path = "Identity/One_Of_Refuses_An_Unknown_Value_By_Name.rs"]
pub mod One_Of_Refuses_An_Unknown_Value_By_Name;

#[path = "Identity/Require_Refuses_A_Missing_Field_By_Name.rs"]
pub mod Require_Refuses_A_Missing_Field_By_Name;

#[path = "Identity/Sealed_Refuses_A_Mismatched_Digest.rs"]
pub mod Sealed_Refuses_A_Mismatched_Digest;

#[path = "Identity/Verify_Accepts_Only_The_Matching_Text.rs"]
pub mod Verify_Accepts_Only_The_Matching_Text;
