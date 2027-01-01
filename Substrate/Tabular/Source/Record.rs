//! # Tabular::Record: one record family's declaration and JSON mechanics
//!
//! ## Contract
//!
//! - `Descriptor::RecordDescriptor` MUST describe one family;
//!   `Key_Mode::DescriptorKey_Mode` drives key collection.
//! - `JSON::Decode::Parse::Fn`/`Parse_Optional::Fn` MUST parse JSON text;
//!   `Encode::*::Fn` MUST render it; `Field::*::Fn` MUST extract string fields
//!   without panicking on a missing or mistyped field.
//!
//! ## Limits
//!
//! - Data and pure JSON mechanics only; no file I/O.

pub mod Codec;

pub mod Descriptor;

pub mod JSON;
