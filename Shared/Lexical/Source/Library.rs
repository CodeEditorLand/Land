//! # Lexicon: the definition compiler for the shape language
//!
//! ## What this is
//!
//! `L!` - the lexicon language: granular atoms and the shapes composed from
//! them, compiled from a proc_macro2 token stream:
//!
//! ```ignore
//! L! {
//!     atom Key(Key) = quote { #Input.get(#Key) };
//!     atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
//!     atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
//!
//!     shape Texted(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
//! }
//! ```
//!
//! `atom` declares a single-step template with an implicit `#Input` hole;
//! `shape` declares a callable lexeme, either a `quote { ... }` template or a
//! pipe of atoms and shapes. A pipe step resolves as an atom first, then as a
//! shape. A cycle is refused with its path; a fold deeper than 64 is refused.
//!
//! The crate is a normal library: `Compile` reads a Rust source string with
//! `proc_macro2::TokenStream::from_str`, `Table` holds the folded rows,
//! `Expand` resolves one call or pipe into ordinary Rust pieces, and `Render`
//! writes the pieces back to text. There is no proc macro here.
//!
//! ## Why it exists
//!
//! Factory expands lexemes into ordinary Rust source before Cargo sees it,
//! so the definition compiler has to be a library the generator can call.
//! Reading the token stream keeps the compiler independent of any syntax tree.
//!
//! ## What it refuses
//!
//! - An item that is not `atom Name(..) = quote { .. };` or `shape Name(..) =
//!   quote { .. } | pipe;`.
//! - A pipe whose first step is not a parameter, or that names an unknown atom
//!   or shape.
//! - A shape that folds into itself, or a fold deeper than 64.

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
