//! # Lexeme::Test::Robustness: malformed inputs and deep nesting
//!
//! ## Contract
//!
//! - Malformed random inputs never panic and deep nesting is refused, not
//!   fatal.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Deep_Nesting_Is_Refused_Not_Fatal;

pub mod Malformed_Inputs_Never_Panic;
