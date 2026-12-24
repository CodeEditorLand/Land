//! # Factory::Global: the shared lexicon, compiled once
//!
//! ## Contract
//!
//! - `Definition.rs` MUST hold the `L!` block; this module MUST compile it once
//!   with `Lexical::Pipeline::Compile` into a thread-local cache.
//! - A definition that does not compile MUST return `Err(String)`; the
//!   proc-macro face renders it as `compile_error!`; no `.expect` in the
//!   engine.
//!
//! ## Limits
//!
//! - One folded shape table per process.
//! - Deterministic and cheap expansion.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Cache;

pub mod Clear;

pub mod Compile;

pub mod Load;
