//! # Eliminate::Transform::Test::Inlined::Basic: categorized test leaves
//!
//! Schema index: declares the test leaves under `Basic/`; each leaf owns one
//! test.

#[path = "Basic/SimpleInline.rs"]
pub mod SimpleInline;

#[path = "Basic/ChainInline.rs"]
pub mod ChainInline;

#[path = "Basic/BinaryExprParens.rs"]
pub mod BinaryExprParens;

#[path = "Basic/BinaryExprNoParensInFnArg.rs"]
pub mod BinaryExprNoParensInFnArg;

#[path = "Basic/QuestionMarkInlined.rs"]
pub mod QuestionMarkInlined;

#[path = "Basic/InlineIntoJSONMacro.rs"]
pub mod InlineIntoJSONMacro;

#[path = "Basic/OutsideLoopStillInlined.rs"]
pub mod OutsideLoopStillInlined;

#[path = "Basic/URLPatternInlined.rs"]
pub mod URLPatternInlined;

#[path = "Basic/ClosureCaptureKept.rs"]
pub mod ClosureCaptureKept;

#[path = "Basic/BlockConstInlined.rs"]
pub mod BlockConstInlined;

#[path = "Basic/TopConstInlined.rs"]
pub mod TopConstInlined;

#[path = "Basic/IfLetScrutineeInlined.rs"]
pub mod IfLetScrutineeInlined;

#[path = "Basic/MatchScrutineeInlined.rs"]
pub mod MatchScrutineeInlined;

#[path = "Basic/IfLetElseInlined.rs"]
pub mod IfLetElseInlined;

#[path = "Basic/FormatCapturePathInlined.rs"]
pub mod FormatCapturePathInlined;
