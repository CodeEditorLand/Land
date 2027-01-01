//! # Lexical::Test::Folder: shape folding, lookup and substitution helpers
//!
//! ## Contract
//!
//! - `Index` MUST find atoms by name and arity and shapes by name.
//! - `Folder::DeclareFolder::Fold` MUST fold pipes into templates and refuse
//!   bad starts, unknown steps, wrong arity, cycles and zero-parameter shape
//!   steps.
//! - `Folder::Argument`, `Composition`, `Hole`, `Strip_Paren` and `Substitute`
//!   MUST implement the documented substitution rules.
//!
//! ## Limits
//!
//! - Small synthetic declarations only; no authored lexicons.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Folder/`; each leaf owns one
//! test.

#[path = "Folder/Lookup.rs"]
pub mod Lookup;

#[path = "Folder/Template.rs"]
pub mod Template;

#[path = "Folder/Support.rs"]
pub mod Support;
