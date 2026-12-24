//! # Projective::Render::Cells: the typed cell model and its table renderers
//!
//! Router for the cell children; each child owns its contract.

#[path = "Cell.rs"]
pub mod Cell;

#[path = "Cell_Of.rs"]
pub mod Cell_Of;

#[path = "Render_Cells.rs"]
pub mod Render_Cells;

#[path = "Table.rs"]
pub mod Table;

#[path = "Text.rs"]
mod Text;
