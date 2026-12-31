//! # Lexeme::Test::Support::Rng: deterministic malformed-input generator
//!
//! ## Contract
//!
//! - `Struct(<Seed>)`: a deterministic generator so a failing case is
//!   reproducible.
//! - `New::Fn(<Seed>)`: build the generator.
//! - `Next::Fn()`: the next 33-bit value.
//! - `Pick::Fn(<Items>)`: one item selected by the next value.

pub mod New;

pub mod Next;

pub mod Pick;

/// A deterministic generator, so a failing case is reproducible.
pub struct SupportRng(u64);
