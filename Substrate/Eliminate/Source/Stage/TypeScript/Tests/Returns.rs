//! # Eliminate::Stage::TypeScript::Tests::Returns: categorized return-reduction test leaves
//!
//! Schema index: declares the test leaves under `Returns/`; each leaf owns one
//! test.

#[path = "Returns/ArrowReturnReduced.rs"]
pub mod ArrowReturnReduced;

#[path = "Returns/ExpressionShapesReduced.rs"]
pub mod ExpressionShapesReduced;

#[path = "Returns/FunctionExpressionReduced.rs"]
pub mod FunctionExpressionReduced;

#[path = "Returns/KeptReturns.rs"]
pub mod KeptReturns;
