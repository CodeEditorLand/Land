//! # Style::Blank::TypeScript::Tests: the TypeScript blank-line suite
//!
//! ## Contract
//!
//! - One leaf per check pins statements, import fences, comment lines and
//!   string delimiters.
//!
//! ## Limits
//!
//! - Tests only; no production code.

mod Fences_Import_Block;

mod Ignores_String_Delimiters;

mod Separates_Statements;

mod Skips_Comment_Line;
