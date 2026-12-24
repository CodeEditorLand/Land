//! # Hosted::Markdown::Inline: inline Markdown and markup helpers
//!
//! ## Contract
//!
//! - Declares the leaves: `Attributes`, `Tag`, `Escape`, `EscapePipe`,
//!   `InlineCode` and `Indent` (`Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Inline` declares its child modules.

pub mod Attributes;

pub mod Escape;

pub mod EscapePipe;

pub mod Indent;

pub mod InlineCode;

pub mod Tag;
