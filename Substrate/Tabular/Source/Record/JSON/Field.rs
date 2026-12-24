//! # Tabular::Record::JSON::Field: extract string fields from JSON values
//!
//! ## Contract
//!
//! - `Str::Fn`, `Strings::Fn`, `Strings_Of::Fn` and `String_Map::Fn` MUST
//!   extract string fields without panicking on a missing or mistyped field.
//!
//! ## Limits
//!
//! - Pure value mechanics; no file I/O.

pub mod Str;

pub mod String_Map;

pub mod Strings;

pub mod Strings_Of;
