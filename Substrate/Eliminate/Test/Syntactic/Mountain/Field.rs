//! # Eliminate::Test::Syntactic::Mountain::Field: categorized test leaves
//!
//! Schema index: declares the test leaves under `Field/`; each leaf owns one
//! test.

#[path = "Field/FieldReadNotMovedPastBaseMove.rs"]
pub mod FieldReadNotMovedPastBaseMove;

#[path = "Field/FieldReadCollidesWithBaseUse.rs"]
pub mod FieldReadCollidesWithBaseUse;

#[path = "Field/FieldPastEffectlessStmt.rs"]
pub mod FieldPastEffectlessStmt;
