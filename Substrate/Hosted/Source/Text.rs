//! # Hosted::Text: canonical text composition and source splicing
//!
//! ## Contract
//!
//! - Declares the leaves: `Join` (join parts with one separator), `Splice`
//!   (apply sorted byte edits) and `ReplaceCaseInsensitive` (case-insensitive
//!   replacement), `Flag` (strict boolean-token parsing) and `Truthy`
//!   (permissive environment/configuration truthiness).
//! - Owns the `Builder::Struct` accumulator: `Builder::Struct::New()`,
//!   `Builder::Struct::Text(<Value>)`, `Builder::Struct::Line(<Value>)`,
//!   `Builder::Struct::Char(<Value>)` and `Builder::Struct::Finish() ->
//!   String`.
//! - `MUST` refuse overlapping or out-of-range splice spans (mechanism:
//!   `Splice::Fn`).
//!
//! ## Limits
//!
//! - `Splice` expects edits sorted by start; callers sort before calling.
//! - No formatting or parsing of the text is performed.
//!
//! Schema index: `Text` declares its child modules and `Builder`.

pub mod Builder;

pub mod Flag;

pub mod Join;

pub mod ReplaceCaseInsensitive;

pub mod Splice;

pub mod Truthy;
