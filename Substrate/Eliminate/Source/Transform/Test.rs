//! # Eliminate::Transform::Test: what the rewriter must produce
//!
//! ## Contract
//!
//! - `Test harness:` the cases pin the rewriter's whole-text output:
//!   `Transform::Run::Fn` over each input compared with `prettyplease`'s
//!   rendering of the expected source.
//! - `MUST` keep every test name as discovery identity (mechanism: `#[test]`
//!   names).
//! - `MUST` compare the whole rendered text, not a fragment (mechanism:
//!   `AssertEliminates`, `AssertUnchanged`).
//!
//! ## Limits
//!
//! - Exercises the reformatting path (`Transform::Run`) only; the
//!   byte-preserving path has its own cases in `Preserve`.
//! - Does not compile the transformed source; only parses and renders it.

//! Schema index: declares the test leaves under `Test/`; each leaf owns one
//! test.

#[path = "Test/Inlined.rs"]
pub mod Inlined;

#[path = "Test/Kept.rs"]
pub mod Kept;

#[path = "Test/Special.rs"]
pub mod Special;

#[path = "Test/Support.rs"]
pub mod Support;
