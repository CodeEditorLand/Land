//! # Hosted::URL: canonical URL and query-string assembly
//!
//! ## Contract
//!
//! - Declares the leaves: `Build` (URL assembly from components),
//!   `Build_Reference` (raw `scheme:[//authority]path[?query][#fragment]`),
//!   `File` (a `file://` URL from a string), `From_Path` / `Try_From_Path`
//!   (canonical `file://` URL from a filesystem path), `Is_File` (whether text
//!   is a usable `file:` URL), `QueryEncode` (query-value percent-encoding)
//!   and `Scheme` (extract and ASCII-fold a URI scheme).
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

pub mod Build_Reference;

pub mod File;

pub mod From_Path;

pub mod Is_File;

pub mod QueryEncode;

pub mod Scheme;

pub mod Try_From_Path;
