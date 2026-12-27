//! # Hosted::URL: canonical URL and query-string assembly
//!
//! ## Contract
//!
//! - Declares the leaves: `Build` (URL assembly from components),
//!   `Build_Reference` (raw `scheme:[//authority]path[?query][#fragment]`),
//!   `File` (a `file://` URL from a string), `From_Path` / `Try_From_Path`
//!   (canonical `file://` URL from a filesystem path), `Fs_Path` (VS
//!   Code-compatible decoded URI payload to filesystem path with Windows
//!   drive/case/separator handling), `Is_File` (whether text is a usable
//!   `file:` URL), `PercentDecode` (VS Code `percentDecode` with malformed
//!   UTF-8 kept literal), `PercentEncode` (VS Code `encodeURIComponentFast` /
//!   `Minimal`), `QueryEncode` (query-value percent-encoding), `Scheme`
//!   (extract and ASCII-fold a URI scheme), `Split_File_Path` (filesystem path
//!   to `(authority, URI path)`) and `To_Path` (`file:` URL to native path).
//! - `MUST` append `?<Query>` and `#<Fragment>` only when non-empty (mechanism:
//!   `Build::Fn`).
//! - `MUST` keep ASCII alphanumerics, `-`, `_`, `.` and `~` unescaped and use
//!   `+` for spaces (mechanism: `QueryEncode::Fn`).
//!
//! ## Limits
//!
//! - `Build` performs no validation or normalisation; components are trusted.
//! - `QueryEncode` encodes UTF-8 bytes one at a time and uses `+` for spaces;
//!   `PercentEncode` uses `%20` and VS Code's reserved table.
//!
//! Schema index: `URL` declares its child modules.

pub mod Build;

pub mod Build_Reference;

pub mod File;

pub mod From_Path;

pub mod Fs_Path;

pub mod Is_File;

pub mod PercentDecode;

pub mod PercentEncode;

pub mod QueryEncode;

pub mod Scheme;

pub mod Split_File_Path;

pub mod To_Path;

pub mod Try_From_Path;
