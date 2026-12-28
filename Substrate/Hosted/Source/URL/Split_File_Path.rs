//! # Hosted::URL::Split_File_Path: split a filesystem path into URI components
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> (String, String)`: mirrors VS Code's `URI.file`
//!   (`uri.ts:307-332`) and treats `<Text>` as a filesystem path, never a URI
//!   string:
//!   - on Windows `\` is normalised to `/`; on other targets backslashes stay
//!     literal filename characters;
//!   - a path beginning with `//` carries the text up to the next `/` as its
//!     `authority` (UNC share); `//shares` with no trailing segment yields
//!     `("shares", "/")`;
//!   - the path is kept verbatim (no `..`/`.` normalisation and no percent
//!     decoding), then a leading `/` is guaranteed: `a.file` -> `/a.file`,
//!     `./c/win/path` -> `/./c/win/path`;
//!   - the Windows drive-letter case is preserved in the URI path
//!     (`C:/win/path` -> `/C:/win/path`); lowercasing happens only in
//!     `Fs_Path`.
//! - `MUST` never panic and always return a path starting with `/`.
//!
//! ## Limits
//!
//! - Does not validate the result the way VS Code's `_validateUri` does.
//! - Windows verbatim prefixes (`\\?\...`) are not stripped; like VS Code,
//!   `\\?\C:\foo` normalises to authority `?` and path `/C:/foo`.

/// Splits a filesystem path into `(authority, path)` in decoded URI form.
pub fn Fn(Text:&str) -> (String, String) {

	#[cfg(windows)]
	let Normalized = crate::Path::Slash::Fn(Text);

	#[cfg(not(windows))]
	let Normalized = Text.to_string();

	let mut Rest = Normalized.as_str();

	let mut Authority = "";

	// A leading `//` introduces a UNC authority; VS Code searches for the next
	// `/` starting at index 2.
	if let Some(After_Slashes) = Rest.strip_prefix("//") {
		match After_Slashes.find('/') {
			Some(Index) => {
				Authority = &After_Slashes[..Index];

				Rest = &After_Slashes[Index..];
			},

			None => {
				Authority = After_Slashes;

				Rest = "/";
			},
		}
	}

	// `_referenceResolution('file', path)`: always a leading slash.
	let Path = if Rest.is_empty() {
		"/".to_string()
	} else if Rest.starts_with('/') {
		Rest.to_string()
	} else {
		format!("/{Rest}")
	};

	(Authority.to_string(), Path)
}
