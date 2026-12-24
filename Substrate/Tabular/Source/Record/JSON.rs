//! # Tabular::Record::JSON: pure JSON parse, render and value extraction
//!
//! ## Contract
//!
//! - `Decode::Parse::Fn` MUST parse text into a JSON value;
//!   `Decode::Parse_Optional::Fn` MUST return `None` on malformed text.
//! - `Encode::Pretty::Fn`/`Encode::Text::Fn` MUST serialize with `serde_json`
//!   (pretty/compact).
//! - `Encode::Tabbed::Fn` MUST serialize pretty JSON indented with tabs,
//!   without a trailing newline.
//! - `Field::Str::Fn`, `Field::Strings::Fn`, `Field::Strings_Of::Fn` and
//!   `Field::String_Map::Fn` MUST extract string fields from JSON values
//!   without panicking on a missing or mistyped field.
//!
//! ## Limits
//!
//! - Pure JSON value mechanics; no file I/O.

pub mod Decode;

pub mod Encode;

pub mod Field;
