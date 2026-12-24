//! # Factory::Expand::Bind: resolve build-time `Bind("key")` calls
//!
//! ## Contract
//!
//! - A whole-call `Bind("key")` MUST ask the `Provider` for token pieces before
//!   falling back to `Lexical::Pipeline::Table::Struct::Expand`.
//! - A malformed `Bind` call MUST be refused with the expected string-literal
//!   shape; an unknown key MUST be refused by key when the provider returns
//!   `Ok(None)`.
//!
//! ## Limits
//!
//! - Key parsing and provider lookup stay separate; `Expand` remains the
//!   token-stream rewriter.
//! - No static lexicon entry for build-time values.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Expand;

mod Key;
