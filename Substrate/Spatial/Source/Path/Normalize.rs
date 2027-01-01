//! # Spatial::Path::Normalize: lexical dot-segment path normalizer
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> String` MUST split on `/`, drop empty and `.` segments, pop
//!   the previous segment for `..` (a leading `..` on an empty stack is a
//!   no-op), and join the remaining segments with `/`.
//!
//! ## Limits
//!
//! - Pure lexical normalization; no filesystem access and no drive/prefix
//!   handling. Backslashes are not separators; use `Slash::Fn` first when
//!   needed.

/// Lexically normalize `.` and `..` path segments and drop empty segments.
pub fn Fn(Path: &str) -> String {
	let mut Stack: Vec<&str> = Vec::new();

	for Segment in Path.split('/') {
		match Segment {
			"" | "." => {},

			".." => {
				Stack.pop();
			},

			Other => Stack.push(Other),
		}
	}

	Stack.join("/")
}
