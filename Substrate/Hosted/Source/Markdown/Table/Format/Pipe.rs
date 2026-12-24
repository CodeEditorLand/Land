//! # Hosted::Markdown::Table::Format::Pipe: pipe-table padding
//!
//! ## Contract
//!
//! - Declares the leaves: `Cells`, `Marks`, `Pad`, `Pipes`, `Reflow` and
//!   `Ruler` (`Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Pipe` declares its child modules.

pub(super) mod Cells;

pub(super) mod Marks;

pub(super) mod Pad;

pub(super) mod Pipes;

pub(super) mod Reflow;

pub(super) mod Ruler;
