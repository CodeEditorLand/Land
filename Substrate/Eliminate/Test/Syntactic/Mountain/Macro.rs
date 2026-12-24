//! # Eliminate::Test::Syntactic::Mountain::Macro: categorized test leaves
//!
//! Schema index: declares the test leaves under `Macro/`; each leaf owns one
//! test.

#[path = "Macro/MountainDataStringIntoJSONMacro.rs"]
pub mod MountainDataStringIntoJSONMacro;

#[path = "Macro/ReferenceIntoMacroKept.rs"]
pub mod ReferenceIntoMacroKept;

#[path = "Macro/LiteralIntoMacroInlined.rs"]
pub mod LiteralIntoMacroInlined;

#[path = "Macro/LiteralIntoFormatCaptureKept.rs"]
pub mod LiteralIntoFormatCaptureKept;

#[path = "Macro/PathIntoFormatCaptureInlined.rs"]
pub mod PathIntoFormatCaptureInlined;

#[path = "Macro/BorrowInsideMacroKept.rs"]
pub mod BorrowInsideMacroKept;

#[path = "Macro/DerefOnceLockIntoJSONMacro.rs"]
pub mod DerefOnceLockIntoJSONMacro;

#[path = "Macro/QuoteInterpolationKept.rs"]
pub mod QuoteInterpolationKept;

#[path = "Macro/StringifyKept.rs"]
pub mod StringifyKept;

#[path = "Macro/ClosureIntoShapeCallKept.rs"]
pub mod ClosureIntoShapeCallKept;
