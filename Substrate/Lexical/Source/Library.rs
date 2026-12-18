//! # Lexical: the definition compiler for the shape language
//!
//! ## Contract
//!
//! - `L!` MUST compile `atom` declarations and `shape` pipes/templates into a
//!   `Table`.
//! - A pipe step MUST resolve as an atom first, then as a shape.
//! - A cycle MUST be refused with its path; a fold deeper than 64 MUST be
//!   refused.
//! - An item not matching `atom Name(..) = quote { .. };` or `shape Name(..) =
//!   quote { .. } | pipe;` MUST be refused.
//! - A pipe whose first step is not a parameter, or that names an unknown atom
//!   or shape, MUST be refused.
//! - `Compile`/`Expand`/`Render` MUST work on `proc_macro2::TokenStream` and
//!   ordinary Rust text; no proc macro here.
//!
//! ## Limits
//!
//! - The compiler is a normal library; Factory owns expansion of authored
//!   files.
//! - Token-stream only: no syntax tree or type checking.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod Block;

pub mod Compile;

pub mod Cursor;

pub mod Expand;

pub mod Folder;

pub mod Index;

pub mod Piece;

pub mod Render;

pub mod Table;

#[cfg(test)]
pub mod Test;
