//! # Hosted::Markdown::Table::Format::Markup: markup-table tree and render
//!
//! ## Contract
//!
//! - Declares the leaves: `Append`, `Attributes`, `Blocks`, `Literal`, `Node`,
//!   `Render`, `Shut` and `Void` (`Fn`/`Struct`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Markup` declares its child modules.

pub(super) mod Append;

pub(super) mod Attributes;

pub(super) mod Blocks;

pub(super) mod Literal;

pub(super) mod Node;

pub(super) mod Render;

pub(super) mod Shut;

pub(super) mod Void;
