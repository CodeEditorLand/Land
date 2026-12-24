//! # Eliminate::Transform::Test::Kept: categorized test leaves
//!
//! Schema index: declares the test leaves under `Kept/`; each leaf owns one
//! test.

#[path = "Kept/MacroAndExprMultiUseKept.rs"]
pub mod MacroAndExprMultiUseKept;

#[path = "Kept/MacroDoubleUseKept.rs"]
pub mod MacroDoubleUseKept;

#[path = "Kept/LoopBodyBindingKept.rs"]
pub mod LoopBodyBindingKept;

#[path = "Kept/WhileBodyBindingKept.rs"]
pub mod WhileBodyBindingKept;

#[path = "Kept/LoopExprBindingKept.rs"]
pub mod LoopExprBindingKept;

#[path = "Kept/DisplayCloneKeptWhenOriginalMovedFirst.rs"]
pub mod DisplayCloneKeptWhenOriginalMovedFirst;

#[path = "Kept/SectionDisplayCloneKeptWhenOriginalMovedFirst.rs"]
pub mod SectionDisplayCloneKeptWhenOriginalMovedFirst;

#[path = "Kept/MultiUseKept.rs"]
pub mod MultiUseKept;

#[path = "Kept/MutKept.rs"]
pub mod MutKept;

#[path = "Kept/FieldKeptWhenBaseMutated.rs"]
pub mod FieldKeptWhenBaseMutated;

#[path = "Kept/CloneKeptWhenBaseMovedThroughReceiver.rs"]
pub mod CloneKeptWhenBaseMovedThroughReceiver;

#[path = "Kept/CloneKeptWhenBaseMutated.rs"]
pub mod CloneKeptWhenBaseMutated;

#[path = "Kept/CloneKeptWhenBaseConsumed.rs"]
pub mod CloneKeptWhenBaseConsumed;

#[path = "Kept/CloneKeptWhenShadowed.rs"]
pub mod CloneKeptWhenShadowed;

#[path = "Kept/LoopFieldReadKept.rs"]
pub mod LoopFieldReadKept;
