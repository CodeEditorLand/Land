//! # Hosted::Markdown::Table::Format::Text: text and character helpers
//!
//! ## Contract
//!
//! - Declares the leaves: `Double`, `Emit`, `Entity`, `Find`, `Quad`, `Single`
//!   and `Strip` (`Fn`/`Const`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Text` declares its child modules.

pub(super) mod Double;

pub(super) mod Emit;

pub(super) mod Entity;

pub(super) mod Find;

pub(super) mod Quad;

pub(super) mod Single;

pub(super) mod Strip;
