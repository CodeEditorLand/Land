//! # Factory::Test::Library::Shape: named, mapped and counted shapes expand
//!
//! ## Contract
//!
//! - Named, lossy, control-flow, mapped and counted shapes, old macro
//!   examples and nested or qualified lexeme calls MUST expand to ordinary
//!   Rust.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Control_Flow_Shapes_Expand;

pub mod Counted_Shape_Expands;

pub mod Lossy_Shape_Expands;

pub mod Mapped_Shapes_Expand;

pub mod Named_Shape_Expands;

pub mod Nested_Lexeme_Expands_To_Fixpoint;

pub mod Old_Macro_Examples_Expand;

pub mod Qualified_Lexeme_Path_Expands;
