//! # Hosted::URL::File: a `file://` URL for a path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String`: renders `file://<Path>`.
//! - `MUST` prefix `file://` and keep the path verbatim (mechanism:
//!   `format!`).
//!
//! ## Limits
//!
//! - Does not percent-encode or normalise the path.
//! - Does not distinguish an absolute path from a relative one.

/// Renders a `file://` URL for a path.
pub fn Fn(Path:&str) -> String { format!("file://{Path}") }
