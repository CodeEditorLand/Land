//! # Lexical::Test::Folder::Template: categorized test leaves
//!
//! Schema index: declares the test leaves under `Template/`; each leaf owns one
//! test.

#[path = "Template/Argument_Turns_Enclosing_Parameters_Into_Holes.rs"]
pub mod Argument_Turns_Enclosing_Parameters_Into_Holes;

#[path = "Template/Composition_Renders_Template_And_Pipe_Bodies.rs"]
pub mod Composition_Renders_Template_And_Pipe_Bodies;

#[path = "Template/Hole_Builds_The_Hash_Identifier_Pair.rs"]
pub mod Hole_Builds_The_Hash_Identifier_Pair;

#[path = "Template/Strip_Paren_Drops_One_Outer_Paren_Pair_Only.rs"]
pub mod Strip_Paren_Drops_One_Outer_Paren_Pair_Only;

#[path = "Template/Substitute_Replaces_Input_And_Arguments_And_Keeps_Unmatched_Hash.rs"]
pub mod Substitute_Replaces_Input_And_Arguments_And_Keeps_Unmatched_Hash;
