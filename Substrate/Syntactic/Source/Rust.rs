//! # Syntactic::Rust: a Rust file, read as a tree
//!
//! ## Contract
//!
//! - `syn` MUST read one Rust file and report declared items and imported
//!   modules; a `use` specifier MUST stay as written (`crate::a::b`).
//! - A file that does not parse MUST be refused; `syn` is strict.
//!
//! ## Limits
//!
//! - Reads source as written; no compilation needed.
//! - No flattened prose `use` string.

pub mod Flatten;

pub mod Fn;

pub mod Join;

pub mod Push;
