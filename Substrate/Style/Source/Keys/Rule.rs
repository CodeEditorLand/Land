//! # Style::Keys::Rule: the key-sort eligibility and line helpers
//!
//! ## Contract
//!
//! - `Is_Script::Fn(Path:&Path) -> bool` reports whether the path has a script
//!   extension.
//! - `Own_Line::Fn(Source:&str, At:usize) -> bool` reports whether only
//!   whitespace precedes a comment on its line.
//!
//! ## Limits
//!
//! - Pure predicates; no sorting.

pub mod Is_Script;

pub mod Own_Line;
