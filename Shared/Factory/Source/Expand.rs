//! # Expand: the two forms `T!` accepts
//!
//! ## What this is
//!
//! A schema index for the two expansion paths: `Call` resolves a named shape
//! against the descriptor table and invokes its emitter; `Pipe` applies a
//! sequence of atoms and shape steps to an expression left to right.
//!
//! ## Why it exists
//!
//! The two forms have separate grammars and separate refusals, so they live
//! in separate files; the root `T!` chooses between them.
//!
//! ## What it refuses
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Call;

pub mod Pipe;
