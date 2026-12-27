//! # Lexical::Test::Token: tokenising and plural-tolerant matching
//!
//! ## Contract
//!
//! - `Tokens::Fn(<Name>)` MUST split PascalCase into lowercase words, keeping
//!   single uppercase letters as separate tokens (`VSCodeAPI` yields `["v",
//!   "s", "code", "a", "p", "i"]`).
//! - `Same::Fn(<Left>, <Right>)` MUST be true for identical words and for a
//!   singular/plural pair, and false for unrelated words.
//! - `Key::Fn(<Name>)` MUST drop a `Provide` prefix, keep only alphanumerics in
//!   lowercase and remove separators such as `-`.
//!
//! ## Limits
//!
//! - Only the listed sample identifiers are asserted; other acronym patterns
//!   and irregular plurals are not covered.
//! - No Unicode identifiers are tested.
//!
//! Because: token matching drives lexical lookup, so its split and plural
//! rules must be exact.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Token/`; each leaf owns one
//! test.
#[path = "Token/Tokens_Splits_PascalCase_Into_Lowercase.rs"]
pub mod Tokens_Splits_PascalCase_Into_Lowercase;

#[path = "Token/Same_Accepts_Exact_And_Plural_Pairs.rs"]
pub mod Same_Accepts_Exact_And_Plural_Pairs;

#[path = "Token/Key_Drops_Provider_Prefix_And_Keeps_Alphanumerics.rs"]
pub mod Key_Drops_Provider_Prefix_And_Keeps_Alphanumerics;

#[path = "Token/Pascal_Canonicalises_Acronym_Words.rs"]
pub mod Pascal_Canonicalises_Acronym_Words;
