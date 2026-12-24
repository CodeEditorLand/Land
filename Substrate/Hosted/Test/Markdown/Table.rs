//! # Hosted::Test::Markdown::Table: pipe-table formatting cases
//!
//! ## Contract
//!
//! - `Format_Keeps_Code_Span_Pipe_In_Cell`: a bar inside a code span stays in
//!   its cell.
//! - `Format_Leaves_Ragged_Row_As_Authored`: a ragged row is left as authored.
//! - `Format_Pads_Pipe_Tables`: pipe tables are padded to their column widths.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Format_Keeps_Code_Span_Pipe_In_Cell;

pub mod Format_Leaves_Ragged_Row_As_Authored;

pub mod Format_Pads_Pipe_Tables;
