//! # Eliminate::Transform::Test::Inlined::Loop: categorized test leaves
//!
//! Schema index: declares the test leaves under `Loop/`; each leaf owns one
//! test.

#[path = "Loop/LoopFieldUnusedBaseInlined.rs"]
pub mod LoopFieldUnusedBaseInlined;

#[path = "Loop/ClosureCloneUnusedBaseInlined.rs"]
pub mod ClosureCloneUnusedBaseInlined;

#[path = "Loop/LoopLiteralInlined.rs"]
pub mod LoopLiteralInlined;
