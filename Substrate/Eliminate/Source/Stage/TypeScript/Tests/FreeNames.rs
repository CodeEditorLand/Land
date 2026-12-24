//! # Eliminate::Stage::TypeScript::Tests::FreeNames: categorized test leaves
//!
//! Schema index: declares the test leaves under `FreeNames/`; each leaf owns
//! one test.

#[path = "FreeNames/MutatedFreeNameKept.rs"]
pub mod MutatedFreeNameKept;

#[path = "FreeNames/ShadowedFreeNameKept.rs"]
pub mod ShadowedFreeNameKept;

#[path = "FreeNames/UnmutatedFreeNameInlined.rs"]
pub mod UnmutatedFreeNameInlined;

#[path = "FreeNames/ClosureCaptureKept.rs"]
pub mod ClosureCaptureKept;

#[path = "FreeNames/LoopFreeNameKept.rs"]
pub mod LoopFreeNameKept;

#[path = "FreeNames/LoopStableNameInlined.rs"]
pub mod LoopStableNameInlined;

#[path = "FreeNames/LoopFieldStableInlined.rs"]
pub mod LoopFieldStableInlined;
