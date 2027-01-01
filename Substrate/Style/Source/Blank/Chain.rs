//! # Style::Blank::Chain: whether a line begins with a chain call
//!
//! ## Contract
//!
//! - `Fn(Line:&str) -> bool` MUST report whether `Line` begins with a chain
//!   call (a leading `.`).
//!
//! ## Limits
//!
//! - Leading whitespace only.

/// Whether `Line` begins with a chain call.
pub fn Fn(Line: &str) -> bool { Line.trim_start().starts_with('.') }
