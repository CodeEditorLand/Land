//! # Hosted::Escape: canonical text escaping
//!
//! ## Contract
//!
//! - Declares the leaves: `HTML` (HTML entity escaping, with `Entity` holding
//!   the canonical entity spellings and `With_Apostrophe` escaping `'` as
//!   `&#39;`), `Record` (one-line backslash record codec) and `Rust` (Rust
//!   string-literal body escaping) and `XML` (the five predefined XML entities,
//!   including `'`).
//! - `MUST` escape `&` before the other HTML entities and every control
//!   character below `0x20` in a Rust literal (mechanism: `HTML::Fn`,
//!   `Rust::Fn`).
//! - `Record::Fn`/`Record::Unescape` `MUST` round-trip every string and refuse
//!   an unknown escape or trailing backslash.
//!
//! ## Limits
//!
//! - `HTML` does not escape `'`.
//! - `Record` escapes only `\\`, tab, newline and carriage return; the caller
//!   owns field separators and line splitting.
//! - `XML` escapes the five predefined entities only; it does not validate XML
//!   or escape control characters.
//! - `Rust` escapes the body of a Rust string literal only: it adds no quotes
//!   and leaves non-ASCII line separators unchanged.
//!
//! Schema index: `Escape` declares its child modules.

pub mod HTML;

pub mod Record;

pub mod Rust;

pub mod XML;
