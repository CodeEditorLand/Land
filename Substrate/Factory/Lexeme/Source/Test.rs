//! # Lexeme::Test: the expansion macro's own suite
//!
//! ## Contract
//!
//! - Eleven checks MUST pin emitted token text, pipe/shape equality, stable
//!   shape numbering, atoms, refusals and robustness.
//! - The macro MUST remain a pure function of its input tokens; tests pin
//!   output and refusals.
//!
//! ## Limits
//!
//! - No consumer crate needed for every case.
//! - Asserts only what the macro must answer.
//!
//! Schema index: declares the category modules `Local`, `Pipe`, `Refusal`,
//! `Robustness`, `Shape` and `Table`, and the shared `Support` fixture; each
//! leaf owns one test.

pub mod Local;

pub mod Pipe;

pub mod Refusal;

pub mod Robustness;

pub mod Shape;

pub mod Support;

pub mod Table;
