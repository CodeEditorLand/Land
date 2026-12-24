//! # Eliminate::Transform::Analyze::Safe::Tests::Safety: categorized test leaves
//!
//! Schema index: declares the test leaves under `Safety/`; each leaf owns one
//! test.

#[path = "Safety/LiteralIsSafe.rs"]
pub mod LiteralIsSafe;

#[path = "Safety/UnsafeBlockIsNotSafe.rs"]
pub mod UnsafeBlockIsNotSafe;

#[path = "Safety/QuestionMarkIsSafe.rs"]
pub mod QuestionMarkIsSafe;

#[path = "Safety/AwaitIsSafe.rs"]
pub mod AwaitIsSafe;

#[path = "Safety/ClosureIsSafe.rs"]
pub mod ClosureIsSafe;

#[path = "Safety/StructLiteralIsSafe.rs"]
pub mod StructLiteralIsSafe;

#[path = "Safety/MacroCallIsSafe.rs"]
pub mod MacroCallIsSafe;

#[path = "Safety/OversizedExprFails.rs"]
pub mod OversizedExprFails;
