//! # Descriptor: the two row types of the lexicon tables
//!
//! ## What this is
//!
//! A schema index for the descriptor rows: `Shape` is one callable lexeme
//! with its stable `Id`, name, parameters, composition and emitter function
//! pointer; `Atom` is one granular step with its name, parameters and emitter.
//!
//! ## Why it exists
//!
//! Both tables are `const` slices of plain rows, so the macro reads nothing at
//! expansion time except its own input tokens. Splitting the row types from
//! the tables keeps the generated `L!` output readable and the reference
//! derivation type-safe.
//!
//! ## What it refuses
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Shape;

pub mod Atom;
