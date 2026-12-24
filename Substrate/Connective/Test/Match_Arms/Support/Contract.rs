//! # Connective::Test::Match_Arms::Support::Contract: categorized fixture leaves
//!
//! Schema index: declares the helper leaves under `Contract/`; each leaf owns
//! one fixture.

#[path = "Contract/Kind.rs"]
pub mod Kind;

#[path = "Contract/Token.rs"]
pub mod Token;

#[path = "Contract/Duplicate.rs"]
pub mod Duplicate;

#[path = "Contract/Allowlisted.rs"]
pub mod Allowlisted;
