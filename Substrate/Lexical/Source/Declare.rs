//! # Lexical::Declare: the `L!` declaration grammar and shape folding
//!
//! ## Contract
//!
//! - `Block::Fn::Fn` MUST parse optional `local`/macro name, `atom`/`shape`
//!   declarations and `|>`/`Then` pipes from `proc_macro2` pieces.
//! - `Folder::DeclareFolder::Fold` MUST fold each shape into one template and
//!   refuse cycles and folds deeper than 64 with a named path.
//! - `Cursor::DeclareCursor` MUST skip trivia on every look and step;
//!   `Index::DeclareIndex` MUST find atoms by name and arity and shapes by
//!   name.
//!
//! ## Limits
//!
//! - Token-stream grammar only; no Rust AST crate.
//! - Folding happens at compile time.

pub mod Block;

pub mod Cursor;

pub mod Folder;

pub mod Index;
