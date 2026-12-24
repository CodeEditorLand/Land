//! # Syntactic::TypeScript::Machine::Impl::Analysis: read, compose, validate, diff and round-trip methods
//!
//! Router for the analysis method children; each child owns its method.

#[path = "Read.rs"]
pub mod Read;

#[path = "Compose.rs"]
pub mod Compose;

#[path = "Validate.rs"]
pub mod Validate;

#[path = "Diff.rs"]
pub mod Diff;

#[path = "Round_Trip.rs"]
pub mod Round_Trip;
