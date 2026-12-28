//! # Hosted::MIME::FromURL: media type for a request URL
//!
//! ## Contract
//!
//! - `Fn(<URL>) -> Option<&'static str>`: drops the query (`?`) and fragment
//!   (`#`) before matching, takes the final `/` or `\` segment, and maps its
//!   extension through `super::FromExtension::Fn`.
//! - Returns `None` when the final segment has no dot, ends in a dot, or names
//!   an extension the canonical table does not list.
//!
//! ## Limits
//!
//! - Does not parse or validate the URL scheme or authority; it only isolates
//!   the final segment. A dot in the host never leaks into the extension.

/// Media type for the final path segment of a URL, or `None` when unknown.
pub fn Fn(URL:&str) -> Option<&'static str> {

	let WithoutSuffix = URL.split(['?', '#']).next().unwrap_or(URL);

	let Segment = WithoutSuffix.rsplit(['/', '\\']).next().unwrap_or("");

	let (_, Extension) = Segment.rsplit_once('.')?;

	super::FromExtension::Fn(Extension)
}
