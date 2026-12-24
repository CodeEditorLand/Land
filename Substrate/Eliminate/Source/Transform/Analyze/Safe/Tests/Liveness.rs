//! # Eliminate::Transform::Analyze::Safe::Tests::Liveness: categorized test leaves
//!
//! Schema index: declares the test leaves under `Liveness/`; each leaf owns one
//! test.

#[path = "Liveness/FreeVarSafeWhenNoStmtsBetween.rs"]
pub mod FreeVarSafeWhenNoStmtsBetween;

#[path = "Liveness/FreeVarSafeWhenVarOnlyBorrowed.rs"]
pub mod FreeVarSafeWhenVarOnlyBorrowed;

#[path = "Liveness/FreeVarUnsafeWhenMovedIntoCall.rs"]
pub mod FreeVarUnsafeWhenMovedIntoCall;

#[path = "Liveness/FreeVarUnsafeWhenMovedIntoStructField.rs"]
pub mod FreeVarUnsafeWhenMovedIntoStructField;

#[path = "Liveness/FreeVarSafeWhenDifferentVarMoved.rs"]
pub mod FreeVarSafeWhenDifferentVarMoved;

#[path = "Liveness/FreeVarUnsafeWhenMovedIntoRPCRequest.rs"]
pub mod FreeVarUnsafeWhenMovedIntoRPCRequest;
