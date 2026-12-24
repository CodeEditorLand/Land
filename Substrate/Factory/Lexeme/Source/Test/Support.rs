//! # Lexeme::Test::Support: shared test fixtures
//!
//! ## Contract
//!
//! - Declares the shared helpers used by the Lexeme test leaves: expansion to
//!   a string, expansion to a result, pipeline expansion and the deterministic
//!   malformed-input generator.
//!
//! ## Limits
//!
//! - Tests only; no production code.
//!
//! Schema index: `Support` declares its child modules; each leaf owns one
//! fixture.

pub mod Expand;

pub mod Expand_Pipeline;

pub mod Expand_Result;

pub mod Rng;
