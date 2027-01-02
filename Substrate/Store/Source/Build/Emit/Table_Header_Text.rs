//! # LibraryStore::Build::Emit::Table_Header_Text: the banner every generated Rust file carries

/// The banner every generated Rust file carries.
/// The documented header of a generated `Table!` template; prose lives in
/// the sibling `Emit/Table.md` asset, fenced so editors do not reformat it.
pub(super) const Const: &str = include_str!("Table.md");

use super::*;
