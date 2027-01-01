//! # Eliminate::Fallback::Size: the default initialiser ceiling
//!
//! ## Contract
//!
//! - `Const`: the default maximum AST node count `1000` for an inlinable
//!   initialiser when no `--MaxSize` is given.
//! - `MUST` be the one value the argument parser and the options default both
//!   read (mechanism: `CLI::Eliminate` and
//!   `Eliminate::Contract::Options::ContractOptionsRow::Default`).
//!
//! ## Limits
//!
//! - Does not measure an initialiser; `Transform::Analyze::Safe::Fn::Fn`
//!   compares its node count against this ceiling.
//!
//! Because: inlining a large expression into a call site can hide a
//! computation the reader expected once.

/// The default maximum AST node count for an inlinable initialiser.
pub const Const: usize = 1000;
