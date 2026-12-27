//! # Hosted::URL::Is_File: whether text is a usable `file:` URL
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> bool` MUST return `true` only when `<Text>` parses as a URL
//!   with the `file` scheme (the URL parser folds the scheme's ASCII case) and
//!   converts to a native path through `Url::to_file_path`.
//!
//! ## Limits
//!
//! - Rejects a `file:` URL whose host or path cannot be represented as a native
//!   path; does not check that the path exists.

/// Whether `Text` is a `file:` URL that converts to a native path.
pub fn Fn(Text:&str) -> bool {
	url::Url::parse(Text).ok().and_then(|URL| URL.to_file_path().ok()).is_some()
}
