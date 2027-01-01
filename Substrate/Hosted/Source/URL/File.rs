//! # Hosted::URL::File: a `file://` URL for a path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String`: renders `file://<Path>`.
//! - `MUST` prefix `file://` and keep the path verbatim (mechanism: `format!`).
//!
//! ## Limits
//!
//! - Does not percent-encode or normalise the path.
//! - Does not distinguish an absolute path from a relative one.
//! - For a filesystem path use `From_Path::Fn` / `Try_From_Path::Fn`, which
//!   render the canonical `file:///` form; this leaf is the literal prefix
//!   for callers that already hold a URI path string.

/// Renders a `file://` URL for a path.
pub fn Fn(Path: &str) -> String { format!("file://{Path}") }
