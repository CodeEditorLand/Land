//! # Factory: the Factory of L
//!
//! ## What this is
//!
//! The one public face of the factory: `Factory::L!` declares the lexicon (or
//! a local one), `Factory::T!` expands a lexeme, `Factory::reference!` derives
//! the how-to from the tables.
//!
//! ## Why it exists
//!
//! The definition compiler (`Lexicon`) and the expansion macro (`L`) are two
//! crates because a proc macro cannot be invoked in the crate that defines
//! it; `Factory` joins them into one name, so a consumer writes
//! `Factory::T!(...)` and a library author writes `Factory::L! { ... }`.
//!
//! ## What it refuses
//!
//! Nothing of its own: it re-exports the macros and holds no logic.

#![allow(non_snake_case)]

pub use L::{T, reference};
pub use Lexicon::L;
