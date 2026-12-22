//! # Hosted::URL: canonical URL and query-string assembly
//!
//! ## Contract
//!
//! - Declares the leaves: `Build` (URL assembly from components), `File` (a `file://`
//!   URL) and `QueryEncode` (query-value percent-encoding).
//! - `MUST` append `?<Query>` and `#<Fragment>` only when non-empty (mechanism:
//!   `Build::Fn`).
//! - `MUST` keep ASCII alphanumerics, `-`, `_`, `.` and `~` unescaped and use
//!   `+` for spaces (mechanism: `QueryEncode::Fn`).
//!
//! ## Limits
//!
//! - `Build` performs no validation or normalisation; components are trusted.
//! - `QueryEncode` encodes UTF-8 bytes one at a time.
//!
//! Schema index: `URL` declares its child modules.

pub mod Build;

pub mod File;

pub mod QueryEncode;
