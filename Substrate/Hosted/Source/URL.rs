//! # Hosted::URL: canonical URL and query-string assembly
//!
//! ## Contract
//!
//! - `Build(<Scheme>, <Authority>, <Path>, <Query>, <Fragment>) -> String`:
//!   assembles `<Scheme>://<Authority><Path>` with `?<Query>` and `#<Fragment>`
//!   appended only when non-empty.
//! - `File(<Path>) -> String`: renders `file://<Path>`.
//! - `Query_Encode(<Text>) -> String`: percent-encodes a query value, keeping
//!   ASCII alphanumerics, `-`, `_`, `.` and `~`, using `+` for spaces and
//!   uppercase hex escapes.
//!
//! ## Limits
//!
//! - `Build` performs no validation or normalisation; components are trusted.
//! - `Query_Encode` encodes UTF-8 bytes one at a time.

/// Assembles a URL from its components without validation or normalisation.
pub fn Build(
	Scheme:&str,

	Authority:&str,

	Path:&str,

	Query:&str,

	Fragment:&str,
) -> String {

	let mut Out = format!("{Scheme}://{Authority}{Path}");

	if !Query.is_empty() {
		Out.push('?');

		Out.push_str(Query);
	}

	if !Fragment.is_empty() {
		Out.push('#');

		Out.push_str(Fragment);
	}

	Out
}

/// Renders a `file://` URL for a path.
pub fn File(Path:&str) -> String { format!("file://{Path}") }

/// Percent-encodes a query value, using `+` for spaces.
pub fn Query_Encode(Text:&str) -> String {

	let mut Out = String::with_capacity(Text.len());

	for Byte in Text.bytes() {
		match Byte {
			b'A'..=b'Z'
			| b'a'..=b'z'
			| b'0'..=b'9'
			| b'-'
			| b'_'
			| b'.'
			| b'~' => {
				Out.push(Byte as char);
			},

			b' ' => Out.push('+'),

			_ => {
				use std::fmt::Write as _;

				let _ = write!(Out, "%{Byte:02X}");
			},
		}
	}

	Out
}
