//! # Eliminate::Fallback: the values an inlining pass falls back to
//!
//! ## Contract
//!
//! - `Schema index`: declares `Glob` (the default file pattern) and `Size` (the
//!   default initialiser ceiling).
//! - `MUST` state each fallback once; the argument parser and the options
//!   default read the same `Const` (mechanism: `CLI::Eliminate` and
//!   `Eliminate::Contract::Options::ContractOptionsRow::Default`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child consts own the values.
//! - Does not define a pass-count default: the transform loops until no binding
//!   is eligible.
//!
//! Because: the size ceiling decides what counts as a small expression and is
//! read by the transform and the argument parser, so one owner keeps the two
//! spellings from drifting apart.

pub mod Glob;

pub mod Size;
