//! # Tabular::Test::JSON: JSON parse, render and extraction
//!
//! ## Contract
//!
//! - `Decode::Parse::Fn(<Text>)` MUST return the parsed value and MUST refuse
//!   malformed text (mechanism: `Result`); `Decode::Parse_Optional::Fn(<Text>)`
//!   MUST return `None` for malformed text.
//! - `Encode::Text::Fn(<Value>)` MUST render compact JSON and
//!   `Encode::Pretty::Fn(<Value>)` MUST render indented JSON.
//! - `Field::Str::Fn(<Value>, <Key>)` MUST return `Some(<String>)` only for a
//!   string field, `Field::Strings::Fn` and `Field::Strings_Of::Fn` MUST return
//!   the string elements of an array, and `Field::String_Map::Fn` MUST return
//!   only string-valued map entries.
//! - Refuses a render failure through `Result` from `Encode::Text::Fn` and
//!   `Encode::Pretty::Fn`.
//!
//! ## Limits
//!
//! - Only the asserted JSON shapes are covered; numeric map values are
//!   deliberately excluded from `Field::String_Map::Fn` and no ordering
//!   guarantee is tested.
//! - `Pretty` is checked only for containing a newline, not for exact
//!   indentation.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `JSON/`; each leaf owns one
//! test.

#[path = "JSON/Parse_And_Parse_Optional_Handle_Valid_And_Malformed_Text.rs"]
pub mod Parse_And_Parse_Optional_Handle_Valid_And_Malformed_Text;

#[path = "JSON/Pretty_And_Text_Render_JSON.rs"]
pub mod Pretty_And_Text_Render_JSON;

#[path = "JSON/Extraction_Helpers_Read_Strings_Arrays_And_Maps.rs"]
pub mod Extraction_Helpers_Read_Strings_Arrays_And_Maps;

#[path = "JSON/Extraction_Helpers_Handle_Missing_And_Mistyped_Fields.rs"]
pub mod Extraction_Helpers_Handle_Missing_And_Mistyped_Fields;

#[path = "JSON/Render_Failures_Surface_As_Errors.rs"]
pub mod Render_Failures_Surface_As_Errors;

#[path = "JSON/Support.rs"]
pub mod Support;
