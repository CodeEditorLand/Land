//! # Hosted::MIME::FromPath: media type for a filesystem path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Option<&'static str>`: maps the path's final extension
//!   through `super::FromExtension::Fn`, ASCII case-insensitively.
//! - Returns `None` for an absent, empty or non-UTF-8 extension, and for any
//!   extension the canonical table does not list.
//!
//! ## Limits
//!
//! - Inspects the path text only: no filesystem access and no content sniffing.

/// Media type for a path's final extension, or `None` when unknown.
pub fn Fn(Path:&Path) -> Option<&'static str> {

	let Extension = Path.extension()?.to_str()?;

	super::FromExtension::Fn(Extension)
}

use std::path::Path;
