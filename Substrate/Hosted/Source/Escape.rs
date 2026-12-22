//! # Hosted::Escape: canonical text escaping
//!
//! ## Contract
//!
//! - Declares the leaves: `HTML` (HTML entity escaping) and `Rust` (Rust
//!   string-literal body escaping).
//! - `MUST` escape `&` before the other HTML entities and every control
//!   character below `0x20` in a Rust literal (mechanism: `HTML::Fn`,
//!   `Rust::Fn`).
//!
//! ## Limits
//!
//! - `HTML` does not escape `'`.
//! - `Rust` escapes the body of a Rust string literal only: it adds no quotes
//!   and leaves non-ASCII line separators unchanged.
//!
//! Schema index: `Escape` declares its child modules.

pub mod HTML;

pub mod Rust;
