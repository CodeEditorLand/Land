//! # Lexical::Pipeline::Compile: read `L!` blocks from Rust source
//!
//! ## Contract
//!
//! - One Rust source string MUST lex with `proc_macro2::TokenStream::from_str`,
//!   find every `L!` call and compile its token tree into a
//!   `Pipeline::Table::PipelineTable` Container row.
//! - Unlexable source MUST return the lexer message; no `L!` block MUST be
//!   named as a refusal; a block failing grammar/fold MUST be refused.
//!
//! ## Limits
//!
//! - One token-stream reader serves shared and local lexicons.
//! - No parser or lossless syntax tree.

pub mod All;

pub mod Body;

pub mod Collect;

pub mod Fn;
