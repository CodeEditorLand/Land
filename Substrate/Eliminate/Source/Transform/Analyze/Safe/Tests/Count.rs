//! # Eliminate::Transform::Analyze::Safe::Tests::Count: categorized test leaves
//!
//! Schema index: declares the test leaves under `Count/`; each leaf owns one
//! test.

#[path = "Count/NodeCountLiteral.rs"]
pub mod NodeCountLiteral;

#[path = "Count/NodeCountBinary.rs"]
pub mod NodeCountBinary;

#[path = "Count/NodeCountCall.rs"]
pub mod NodeCountCall;
