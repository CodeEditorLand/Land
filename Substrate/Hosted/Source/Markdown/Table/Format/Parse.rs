//! # Hosted::Markdown::Table::Format::Parse: markup-table source scan
//!
//! ## Contract
//!
//! - Declares the leaves: `Element`, `End` and `Parse` (`Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Parse` declares its child modules.

pub(super) mod Element;

pub(super) mod End;

pub(super) mod Parse;
