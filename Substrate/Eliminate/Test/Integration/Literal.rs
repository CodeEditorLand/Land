//! # Eliminate::Test::Integration::Literal: categorized integration test leaves
//!
//! Schema index: declares the integration test leaves under `Literal/`; each
//! leaf owns one test.

#[path = "Literal/Simple.rs"]
mod Simple;

#[path = "Literal/CastExpr.rs"]
mod CastExpr;

#[path = "Literal/StructLiteral.rs"]
mod StructLiteral;

#[path = "Literal/BorrowInline.rs"]
mod BorrowInline;

#[path = "Literal/QuestionMark.rs"]
mod QuestionMark;
