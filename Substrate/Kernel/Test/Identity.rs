//! # Kernel::Test::Identity: digests, canonical text and validation faults
//!
//! ## Contract
//!
//! - `Identity::Digest_Of(<Text>)` MUST be deterministic and a 64-character
//!   lowercase hex string.
//! - `Identity::Digest(<Parts>)` MUST join parts with `|` and digest that text.
//! - `Identity::Canonical(<Text>)` MUST fold tabs, newlines and carriage
//!   returns to single spaces.
//! - `Identity::Verify(<Text>, &<Digest>)` MUST accept only the matching
//!   digest.
//! - `Identity::Require(<Subject>, <Fields>)` MUST refuse a missing or empty
//!   field naming that field (mechanism: `Result`).
//! - `Identity::One_Of(<Subject>, <Id>, <Field>, <Value>, <Allowed>)` MUST
//!   refuse a value outside the allowed set, naming `<Field>` (mechanism:
//!   `Result`).
//! - `Identity::Sealed(<Subject>, <Id>, <Stored>, <Computed>)` MUST refuse a
//!   digest mismatch, naming the stored and computed digests (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Covers only the four validation helpers and sample inputs; it does not
//!   test hash collision behaviour or arbitrary field sets.
//!
//! Because: error text is asserted by callers, so the field names and digest
//! wording are part of the contract.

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

use Kernel::Identity;

#[test]
fn digest_is_deterministic_lowercase_hex() {
	let A = Identity::Digest_Of("hello");

	let B = Identity::Digest_Of("hello");

	assert_eq!(A, B);

	assert_eq!(A.len(), 64);

	assert!(
		A.chars()
			.all(|Each| Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase())
	);
}

#[test]
fn digest_joins_parts_with_pipe() {
	assert_eq!(Identity::Digest(&["a", "b"]), Identity::Digest_Of("a|b"));
}

#[test]
fn canonical_folds_whitespace() {
	assert_eq!(Identity::Canonical("a\tb\nc\rd"), "a b c d");
}

#[test]
fn verify_accepts_only_the_matching_text() {
	let D = Identity::Digest_Of("x");

	assert!(Identity::Verify("x", &D));

	assert!(!Identity::Verify("y", &D));
}

#[test]
fn require_refuses_a_missing_field_by_name() {
	let Fault = Identity::Require("row", &[("A", "1"), ("B", "")]).unwrap_err();

	assert!(Fault.contains("needs a B"), "got: {Fault}");

	assert!(Identity::Require("row", &[("A", "1")]).is_ok());
}

#[test]
fn one_of_refuses_an_unknown_value_by_name() {
	assert!(Identity::One_Of("row", "id", "Kind", "x", &["x", "y"]).is_ok());

	let Fault =
		Identity::One_Of("row", "id", "Kind", "z", &["x", "y"]).unwrap_err();

	assert!(Fault.contains("unknown Kind"), "got: {Fault}");
}

#[test]
fn sealed_refuses_a_mismatched_digest() {
	assert!(Identity::Sealed("row", "id", "d", "d").is_ok());

	let Fault = Identity::Sealed("row", "id", "a", "b").unwrap_err();

	assert!(Fault.contains("digest `a` != computed `b`"), "got: {Fault}");
}
