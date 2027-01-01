//! # Syntactic::TypeScript::Emit::Regex: escape a value for a regex pattern
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: prefixes every regular-expression metacharacter
//!   (`\ ^ $ . | ? * + ( ) [ ] { } /`) with `\` so the value matches literally
//!   inside a JavaScript regular-expression literal.
//! - Delegates the single escape table to
//!   `Hosted::Regex::Escape_JavaScript::Fn`; `MUST` leave every other character
//!   unchanged.
//!
//! ## Limits
//!
//! - Pattern body only: it adds no `/.../flags` delimiters and does not
//!   validate regex syntax; `-`, `,`, `:` and `=` outside character classes are
//!   intentionally not escaped.

/// Escape a value for the body of a regular-expression literal.
pub fn Fn(Value: &str) -> String { Hosted::Regex::Escape_JavaScript::Fn(Value) }
