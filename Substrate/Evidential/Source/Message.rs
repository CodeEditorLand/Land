//! # Evidential::Message: validation for the error message standard
//!
//! ## Contract
//!
//! - `Check::Fn(<Text>)` MUST refuse empty text, multi-line text, a trailing
//!   period, an uppercase `FATAL:` prefix and `Cannot` phrasing.
//! - `Code::Fn(<Code>)` MUST accept `Land.<Part>.<Part>` and MUST refuse a
//!   non-`Land` root or an empty segment.
//! - `ID::Fn(<ID>)` MUST accept lowercase-hyphen identifiers and MUST refuse
//!   uppercase, underscore or leading-hyphen forms.
//!
//! ## Limits
//!
//! - Pure validators; no I/O and no record vocabulary.

pub mod Check;

pub mod Code;

pub mod ID;
