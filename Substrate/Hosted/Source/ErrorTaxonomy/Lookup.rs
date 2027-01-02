//! # Hosted::ErrorTaxonomy::Lookup: exact lookup, catch-all classification and free-text classification
//!
//! ## Contract
//!
//! - `Find::Fn` is the exact lookup by stable code; `Unknown::Fn` returns the
//!   catch-all row (`common.internal.unknown`) and `UnknownCode::Const` is its
//!   stable code.
//! - `Classify::Fn` never fails: an unknown code yields the catch-all row.
//! - `Classify_Text::Fn` recognizes a leading `code: ` prefix and the common
//!   filesystem/transport/serialization phrases before falling back to the
//!   caller's code.
//!
//! ## Limits
//!
//! - Pure lookups over `Entry::Table::Const`; no I/O or clock.

pub mod Classify;

pub mod Classify_Text;

pub mod Find;

pub mod Unknown;

pub mod UnknownCode;
