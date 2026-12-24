//! # Eliminate::Test::Syntactic::Inlined::Basic: categorized test leaves
//!
//! Schema index: declares the test leaves under `Basic/`; each leaf owns one
//! test.

#[path = "Basic/SimpleInline.rs"]
pub mod SimpleInline;

#[path = "Basic/ChainInline.rs"]
pub mod ChainInline;

#[path = "Basic/ShadowFirstThenInline.rs"]
pub mod ShadowFirstThenInline;

#[path = "Basic/BinaryExprParens.rs"]
pub mod BinaryExprParens;

#[path = "Basic/BinaryExprNoParensInFnArg.rs"]
pub mod BinaryExprNoParensInFnArg;

#[path = "Basic/QuestionMarkInlined.rs"]
pub mod QuestionMarkInlined;

#[path = "Basic/StructInlined.rs"]
pub mod StructInlined;

#[path = "Basic/JSONMacroInlined.rs"]
pub mod JSONMacroInlined;
