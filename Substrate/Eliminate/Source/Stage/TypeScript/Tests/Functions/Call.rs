//! # Eliminate::Stage::TypeScript::Tests::Functions::Call: categorized test leaves
//!
//! Schema index: declares the test leaves under `Call/`; each leaf owns one
//! test.

#[path = "Call/FunctionCallInlined.rs"]
pub mod FunctionCallInlined;

#[path = "Call/AsyncFunctionInlined.rs"]
pub mod AsyncFunctionInlined;

#[path = "Call/ArrowCalleeParenthesised.rs"]
pub mod ArrowCalleeParenthesised;

#[path = "Call/FunctionAsCallbackInlined.rs"]
pub mod FunctionAsCallbackInlined;
