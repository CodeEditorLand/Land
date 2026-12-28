//! # CLI::Run::Query: read one or list store records
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Evaluation` groups the ask, check and eval verbs: `Ask`, `Checks` and
//!   `Eval`.
//! - `Records` groups the record readers: `Changes`, `Channels`, `Columns`,
//!   `Composition`, `Concepts`, `Consumer_Show` and `Consumers`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Query::<Child>`) remains valid.

pub mod Evaluation;

pub mod Records;

pub use Evaluation::*;

pub use Records::*;
