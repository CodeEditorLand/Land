//! # Hosted::Escape: canonical text escaping
//!
//! ## Contract
//!
//! - Declares the leaves: `HTML` (HTML entity escaping), `Rust` (Rust
//!   string-literal body escaping) and `XML` (the five predefined XML entities,
//!   including `'`).
//! - `MUST` escape `&` before the other HTML entities and every control
//!   character below `0x20` in a Rust literal (mechanism: `HTML::Fn`,
//!   `Rust::Fn`).
//!
//! ## Limits
//!
//! - `HTML` does not escape `'`.
//! - `XML` escapes the five predefined entities only; it does not validate XML
//!   or escape control characters.
//! - `Rust` escapes the body of a Rust string literal only: it adds no quotes
//!   and leaves non-ASCII line separators unchanged.
//!
//! Schema index: `Escape` declares its child modules.

pub mod HTML;

pub mod Rust;

pub mod XML;
