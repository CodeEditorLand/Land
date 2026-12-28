//! # Hosted::URL::From_Path: canonical `file://` URL for a filesystem path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String`: renders an absolute filesystem path as a canonical
//!   `file://` URL through `url::Url::from_file_path`, so a Windows drive path becomes
//!   `file:///C:/...` and spaces are percent-encoded.
//! - `MUST` fall back to `file://<lossy path>` when the path cannot be
//!   represented as an absolute file URL (mechanism: `Try_From_Path::Fn`).
//!
//! ## Limits
//!
//! - The fallback is not a valid URL for relative paths; callers that must
//!   distinguish failure use `Try_From_Path::Fn` directly.

/// Canonical `file://` URL for a filesystem path, with a literal fallback.
pub fn Fn(Path:&std::path::Path) -> String {

	super::Try_From_Path::Fn(Path)
		.unwrap_or_else(|| format!("file://{}", Path.to_string_lossy()))
}
