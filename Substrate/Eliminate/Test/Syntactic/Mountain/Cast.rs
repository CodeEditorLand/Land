//! # Eliminate::Test::Syntactic::Mountain::Cast: categorized test leaves
//!
//! Schema index: declares the test leaves under `Cast/`; each leaf owns one
//! test.

#[path = "Cast/CastExprInlined.rs"]
pub mod CastExprInlined;

#[path = "Cast/CastExprNeedsParen.rs"]
pub mod CastExprNeedsParen;
