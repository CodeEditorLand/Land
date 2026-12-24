//! # Eliminate::Test::Syntactic::Inlined: categorized test leaves
//!
//! Schema index: declares the test leaves under `Inlined/`; each leaf owns one
//! test.

#[path = "Inlined/Basic.rs"]
pub mod Basic;

#[path = "Inlined/Expressions.rs"]
pub mod Expressions;
