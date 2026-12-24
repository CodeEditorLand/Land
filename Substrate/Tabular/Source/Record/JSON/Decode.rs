//! # Tabular::Record::JSON::Decode: parse JSON text
//!
//! ## Contract
//!
//! - `Parse::Fn` MUST parse text into a JSON value; `Parse_Optional::Fn` MUST
//!   return `None` on malformed text.
//!
//! ## Limits
//!
//! - Pure value mechanics; no file I/O.

pub mod Parse;

pub mod Parse_Optional;
