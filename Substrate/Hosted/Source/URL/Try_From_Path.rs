//! # Hosted::URL::Try_From_Path: canonical `file://` URL when representable
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Option<String>`: returns the canonical `file://` URL through
//!   `url::Url::from_file_path`, so a Windows drive path becomes `file:///C:/...`
//!   and spaces are percent-encoded; `None` when the path is relative or cannot
//!   be represented.
//!
//! ## Limits
//!
//! - Pure conversion; does not check that the path exists.

/// Canonical `file://` URL for an absolute filesystem path, if representable.
pub fn Fn(Path:&std::path::Path) -> Option<String> {

	url::Url::from_file_path(Path).ok().map(|URL| URL.to_string())
}
