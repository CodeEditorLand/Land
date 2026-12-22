//! # Hosted::Template: parameterised asset templates
//!
//! ## Contract
//!
//! - Declares the leaves: `Apply` (placeholder substitution), `Items`
//!   (comma-terminated items one per line) and `Lines` (items one per line, no
//!   trailing newline).
//! - `MUST` leave an unknown placeholder untouched (mechanism: `Apply::Fn`).
//! - `MUST` return `""` for an empty item list (mechanism: `Items::Fn`/
//!   `Lines::Fn`).
//!
//! ## Limits
//!
//! - Pure string substitution: no escaping, parsing or validation is performed.
//! - Placeholders are exact tokens supplied by the caller (for example
//!   `__ROWS__`), so a template author keeps them syntactically valid
//!   TypeScript (an identifier in an expression slot, or text inside a
//!   comment).
//!
//! Schema index: `Template` declares its child modules.

pub mod Apply;

pub mod Items;

pub mod Lines;
