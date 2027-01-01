//! # Factory::Local: a crate's local lexemes
//!
//! ## Contract
//!
//! - One scan of a crate's authored files MUST read its `L! { local ... }`
//!   blocks and compile each into a `Lexical::Pipeline::Table::PipelineTable`
//!   Container row by macro name.
//! - A malformed block MUST be returned with the compiler's message; a file
//!   with no local block MUST yield an empty list, not an error.
//!
//! ## Limits
//!
//! - Local lexemes live beside their owning crate; no hand list.
//! - The language kernel names no crate or domain concept.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Compile;

pub mod Find;
