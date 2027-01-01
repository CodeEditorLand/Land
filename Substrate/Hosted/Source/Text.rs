//! # Hosted::Text: canonical text composition and source splicing
//!
//! ## Contract
//!
//! - Declares the leaves: `Join` (join parts with one separator), `Splice`
//!   (apply sorted byte edits) and `ReplaceCaseInsensitive` (case-insensitive
//!   replacement), `Flag` (strict boolean-token parsing) and `Truthy`
//!   (permissive environment/configuration truthiness),
//!   `Starts_Ignore_ASCII_Case` and `Ends_Ignore_ASCII_Case` (allocation-free
//!   ASCII case-insensitive prefix/suffix checks), `Next_Char` (checked UTF-8
//!   character advance at a byte offset, `None` off the end or inside a
//!   character) and `Region` (replace the body of one marker-delimited
//!   generated region inside a hand-authored host file, preserving every byte
//!   outside the markers).
//! - Owns the `Builder::TextBuilderRow` accumulator:
//!   `Builder::TextBuilderRow::New()`,
//!   `Builder::TextBuilderRow::Text(<Value>)`,
//!   `Builder::TextBuilderRow::Line(<Value>)`,
//!   `Builder::TextBuilderRow::Char(<Value>)` and
//!   `Builder::TextBuilderRow::Finish() -> String`; every fragment appends to
//!   one owned `String` buffer in place.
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

pub mod Next_Char;

pub mod Region;

pub mod ReplaceCaseInsensitive;

pub mod Splice;

pub mod Starts_Ignore_ASCII_Case;

pub mod Ends_Ignore_ASCII_Case;

pub mod Truthy;
