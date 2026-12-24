//! # Eliminate::Test::Syntactic::Kept: categorized test leaves
//!
//! Schema index: declares the test leaves under `Kept/`; each leaf owns one
//! test.

#[path = "Kept/MultiUseKept.rs"]
pub mod MultiUseKept;

#[path = "Kept/MutKept.rs"]
pub mod MutKept;

#[path = "Kept/DestructuringKept.rs"]
pub mod DestructuringKept;

#[path = "Kept/MacroDoubleReferenceKept.rs"]
pub mod MacroDoubleReferenceKept;

#[path = "Kept/ClosureCaptureKept.rs"]
pub mod ClosureCaptureKept;

#[path = "Kept/SizeThresholdKept.rs"]
pub mod SizeThresholdKept;

#[path = "Kept/UnsafeNotInlined.rs"]
pub mod UnsafeNotInlined;

#[path = "Kept/LetElseKept.rs"]
pub mod LetElseKept;
