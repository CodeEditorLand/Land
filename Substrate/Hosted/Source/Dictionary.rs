//! # Hosted::Dictionary: Dictionary.json surface-set loading
//!
//! ## Contract
//!
//! - Declares the leaves: `Error` (a read, parse or shape failure), `Value`
//!   (one file as a parsed value), `Surfaces` (lenient extraction), `Checked`
//!   (validated extraction), `ReadChecked` and `ReadUnchecked` (the two
//!   file-reading entries).
//! - `MUST` refuse an unreadable, malformed or malformed-shape dictionary with
//!   an `Error::DictionaryErrorEnum` carrying the exact underlying message (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Empty surface sets are returned, not refused; callers decide whether an
//!   empty dictionary is `Dictionary_Missing`.
//!
//! Schema index: `Dictionary` declares its child modules.

pub mod Checked;

pub mod Error;

pub mod ReadChecked;

pub mod ReadUnchecked;

pub mod Surfaces;

pub mod Value;
