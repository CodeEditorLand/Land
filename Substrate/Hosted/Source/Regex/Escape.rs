//! # Hosted::Regex::Escape: quote literal text for a Rust regex
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: backslash-escapes every Rust `regex` metacharacter
//!   through `regex::escape`, so the result matches `<Text>` literally inside a
//!   larger pattern.
//! - `MUST` round-trip: `Is_Match::Fn(&Escape::Fn(Text), Text)` is true and the
//!   escaped pattern matches no other text.
//!
//! ## Limits
//!
//! - Rust `regex` syntax only; JavaScript regex literals also escape `/` and
//!   are owned by `Syntactic::TypeScript::Emit::Regex`.

/// Escapes literal text so it matches itself as a Rust regular expression.
pub fn Fn(Text: &str) -> String { regex::escape(Text) }
