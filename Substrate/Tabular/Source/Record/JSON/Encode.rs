//! # Tabular::Record::JSON::Encode: render JSON values
//!
//! ## Contract
//!
//! - `Pretty::Fn`/`Text::Fn` MUST serialize with `serde_json`;
//!   `Tabbed::Fn` MUST serialize pretty JSON indented with tabs without a
//!   trailing newline.
//!
//! ## Limits
//!
//! - Pure value mechanics; no file I/O.

pub mod Pretty;

pub mod Tabbed;

pub mod Text;
