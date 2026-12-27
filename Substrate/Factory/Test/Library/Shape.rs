//! # Factory::Test::Library::Shape: named, mapped and counted shapes expand
//!
//! ## Contract
//!
//! - Named, lossy, extraction, control-flow, mapped and counted shapes, old
//!   macro examples and nested or qualified lexeme calls MUST expand to
//!   ordinary Rust. Alias, value and fallible shapes MUST expand to their
//!   documented reads, and every representative expansion MUST parse through
//!   `syn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Shape/Control_Flow_Shapes_Expand.rs"]
pub mod Control_Flow_Shapes_Expand;

#[path = "Shape/Counted_Shape_Expands.rs"]
pub mod Counted_Shape_Expands;

#[path = "Shape/Extraction_Shapes_Expand.rs"]
pub mod Extraction_Shapes_Expand;

#[path = "Shape/Lossy_Shape_Expands.rs"]
pub mod Lossy_Shape_Expands;

#[path = "Shape/Mapped_Shapes_Expand.rs"]
pub mod Mapped_Shapes_Expand;

#[path = "Shape/Named_Shape_Expands.rs"]
pub mod Named_Shape_Expands;

#[path = "Shape/Nested_Lexeme_Expands_To_Fixpoint.rs"]
pub mod Nested_Lexeme_Expands_To_Fixpoint;

#[path = "Shape/Old_Macro_Examples_Expand.rs"]
pub mod Old_Macro_Examples_Expand;

#[path = "Shape/Qualified_Lexeme_Path_Expands.rs"]
pub mod Qualified_Lexeme_Path_Expands;

#[path = "Shape/Alias_Shapes_Expand.rs"]
pub mod Alias_Shapes_Expand;

#[path = "Shape/Value_Shapes_Expand.rs"]
pub mod Value_Shapes_Expand;

#[path = "Shape/Fallible_Shapes_Expand.rs"]
pub mod Fallible_Shapes_Expand;

#[path = "Shape/Shape_Expansions_Parse_As_Rust.rs"]
pub mod Shape_Expansions_Parse_As_Rust;

#[path = "Shape/Shape_Table_Covers_Definition.rs"]
pub mod Shape_Table_Covers_Definition;
