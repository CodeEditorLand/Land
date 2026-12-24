//! # CLI::Run::Query::Evaluation: the ask, check and eval verbs
//!
//! Router for the evaluation children; each child owns its contract.

#[path = "Ask.rs"]
pub mod Ask;

#[path = "Checks.rs"]
pub mod Checks;

#[path = "Eval.rs"]
pub mod Eval;
