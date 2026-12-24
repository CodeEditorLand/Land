//! # Eliminate::Test::Syntactic::Mountain::Binding::Scope: categorized test leaves
//!
//! Schema index: declares the test leaves under `Scope/`; each leaf owns one
//! test.

#[path = "Scope/ClosureLocalBindingsInlined.rs"]
pub mod ClosureLocalBindingsInlined;

#[path = "Scope/RangeDoubleBoundKept.rs"]
pub mod RangeDoubleBoundKept;

#[path = "Scope/PreCloneForMoveClosureKept.rs"]
pub mod PreCloneForMoveClosureKept;

#[path = "Scope/ResolveLogLevelInlined.rs"]
pub mod ResolveLogLevelInlined;

#[path = "Scope/LoopBodySingleUseInlined.rs"]
pub mod LoopBodySingleUseInlined;

#[path = "Scope/ShorthandFieldBecomesExplicit.rs"]
pub mod ShorthandFieldBecomesExplicit;

#[path = "Scope/NonAdjacentCallKept.rs"]
pub mod NonAdjacentCallKept;

#[path = "Scope/NonAdjacentLiteralInlined.rs"]
pub mod NonAdjacentLiteralInlined;
