//! # Style::Keys::Tests: the key-sort suite
//!
//! ## Contract
//!
//! - One leaf per check pins flat sorting, nested sorting and spread skipping.
//!
//! ## Limits
//!
//! - Tests only; no production code.

mod KeepsSpreadObjectAlone;

mod MovesTrailingCommentWithKey;

mod PreservesTrailingCommentSeparator;

mod Script;

mod SortsNestedTypeScriptObjectKeys;

mod SortsTypeScriptObjectKeys;
