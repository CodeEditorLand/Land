//! # Constructive::Registry::Macro: registry declaration macros
//!
//! ## Contract
//!
//! - `Emit_Registry!`, `Render_Registry!`, `Table!` and `Table_Expanded!`
//!   expand one table line into writers, renderers and the registry list.

#[macro_use]
pub mod Emit_Registry;

#[macro_use]
pub mod Render_Registry;

#[macro_use]
pub mod Table;

#[macro_use]
pub mod Table_Expanded;
