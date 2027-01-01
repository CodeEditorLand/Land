//! # Lexical::Test::Block: declaration grammar, argument splitting and cursor
//!
//! ## Contract
//!
//! - `Block::Fn::Fn` MUST parse `atom`/`shape` declarations, `local` names and
//!   `|>`/`Then` pipes, and refuse malformed kinds, bodies and parameters.
//! - `Block::Argument::Fn` MUST split top-level commas, preserve nested groups
//!   and drop a trailing comma rather than inventing an empty argument.
//! - `Cursor::DeclareCursor` MUST skip trivia on every look and step.
//!
//! ## Limits
//!
//! - Fixed source samples only; no exhaustive Rust token coverage.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Block/`; each leaf owns one
//! test.

#[path = "Block/Fn_Parses_Atoms_Shapes_And_Pipes.rs"]
pub mod Fn_Parses_Atoms_Shapes_And_Pipes;

#[path = "Block/Fn_Reads_Local_Names_And_Flags.rs"]
pub mod Fn_Reads_Local_Names_And_Flags;

#[path = "Block/Fn_Refuses_Malformed_Declarations.rs"]
pub mod Fn_Refuses_Malformed_Declarations;

#[path = "Block/Argument_Splits_Top_Level_Commas_And_Drops_Trailing_Comma.rs"]
pub mod Argument_Splits_Top_Level_Commas_And_Drops_Trailing_Comma;

#[path = "Block/Cursor_Skips_Trivia_On_Every_Look_And_Step.rs"]
pub mod Cursor_Skips_Trivia_On_Every_Look_And_Step;

#[path = "Block/Support.rs"]
pub mod Support;
