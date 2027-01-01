//! # Hosted::URL::To_Path: native filesystem path from a `file:` URL
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<PathBuf>`: parses `<Text>` as a URL and converts it
//!   to a native path through `url::Url::to_file_path`, so `file:///C:/...`
//!   becomes the native Windows drive path and percent escapes are decoded
//!   once; `None` when the text is not a valid URL, is not a `file:` URL or
//!   cannot be represented as a native path.
//!
//! ## Limits
//!
//! - Pure conversion; does not check that the path exists.
//! - Uses the `url` crate's conversion (which lowercases or preserves the drive
//!   letter per platform); VS Code `URI.parse` + `fsPath` parity that also
//!   lowercases the drive letter on every platform lives in
//!   `Hosted::URL::FS_Path`.

/// Converts a `file:` URL string to a native filesystem path.
pub fn Fn(Text: &str) -> Option<std::path::PathBuf> {
	url::Url::parse(Text).ok()?.to_file_path().ok()
}
