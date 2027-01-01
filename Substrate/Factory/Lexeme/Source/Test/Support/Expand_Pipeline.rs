//! # Lexeme::Test::Support::Expand_Pipeline: expand a pipe source
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> String` expands a pipeline source the same way as any
//!   other source.

/// Expand a pipeline source.
pub fn Fn(Source: &str) -> String { super::Expand::Fn(Source) }
