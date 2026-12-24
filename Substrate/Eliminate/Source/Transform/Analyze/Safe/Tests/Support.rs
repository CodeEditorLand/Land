//! # Eliminate::Transform::Analyze::Safe::Tests::Support: shared fixtures for Tests tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/ParseExpr.rs"]
pub mod ParseExpr;

#[path = "Support/ParseStmts.rs"]
pub mod ParseStmts;
