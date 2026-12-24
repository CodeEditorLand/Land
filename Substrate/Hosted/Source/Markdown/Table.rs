//! # Hosted::Markdown::Table: pipe tables and their formatting
//!
//! ## Contract
//!
//! - Declares the leaves: `Align` (`Align::Enum`), `Row`, `Rule`, `Format`
//!   (`Format::Fn`, the pipe-table normaliser) and `Table` (`Table::Struct`,
//!   the builder with `New`, `Align`, `Row`, `Text`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Table` declares its child modules.

pub mod Align;

pub mod Format;

pub mod Row;

pub mod Rule;

pub mod Table;
