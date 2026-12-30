//! # LibraryStore::Test::Discard: typed null acknowledgements and the silent-null scan
//!
//! ## Contract
//!
//! - `Discard::Ack(Reason)` MUST answer `null` and carry its reason text.
//! - `Discard::Ack_With::<E>(Reason)` MUST answer `null` for a non-`String`
//!   error type.
//! - `Discard::Unhandled` and `Discard::Routed(None, ...)` MUST return an
//!   error, never `null`.
//! - `Discard::Scan_Source` MUST count raw `Ok(Value::Null)` /
//!   `Ok(json!(null))` expressions as `Silent` and `Discard::Ack` /
//!   `Discard::Ack_With::Fn` calls as `Typed`, ignoring comments, strings and
//!   match patterns, refusing malformed Rust source, and token-scanning
//!   item-position macro bodies while leaving expression-macro bodies outside
//!   the AST scope.
//!
//! ## Limits
//!
//! - The scan checks exact dispatch-table forms; semantic truth of a reason is
//!   not provable here.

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

#[path = "Discard/ack_answers_null_and_keeps_its_reason.rs"]
pub mod ack_answers_null_and_keeps_its_reason;

#[path = "Discard/ack_with_answers_null_for_a_non_string_error_type.rs"]
pub mod ack_with_answers_null_for_a_non_string_error_type;

#[path = "Discard/unhandled_and_routed_refuse_a_missing_route.rs"]
pub mod unhandled_and_routed_refuse_a_missing_route;

#[path = "Discard/scan_counts_silent_nulls_and_typed_acks.rs"]
pub mod scan_counts_silent_nulls_and_typed_acks;
