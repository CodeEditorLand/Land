//! # Reactor::Codec::CodecError: structured validation failure
//!
//! ## Contract
//!
//! - `path` is the location of the failing value: empty for the root, one
//!   segment per object field name, and `[index]` for each array element.
//! - `expected` is the stable description of the expected shape, `actual` is a
//!   short deterministic description of the offending value (`"null"`,
//!   `"boolean"`, `"number"`, `"string"`, `"array"`, `"object"`, `"missing"` or
//!   a quoted literal), and `message` explains the specific failure.
//! - `Display` renders `at <path>: expected <expected>, got <actual>:
//!   <message>` with `$` for the root path.
//!
//! ## Limits
//!
//! - Error paths are diagnostic strings, not typed pointers into the input.
//! - Long string values are truncated in `actual`; the original value is never
//!   retained by the error.

use std::fmt::{Display, Formatter};

/// One structured validation failure with its path and expected shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodecError {
	/// Location of the failing value from the root.
	pub path: Vec<String>,

	/// Stable description of the expected shape.
	pub expected: String,

	/// Short deterministic description of the offending value.
	pub actual: String,

	/// Specific explanation of the failure.
	pub message: String,
}

impl CodecError {
	/// Build a structured error at `Path`.
	pub fn new(
		Path: &[String],

		Expected: &str,

		Actual: &str,

		Message: &str,
	) -> Self {
		Self {
			path: Path.to_vec(),

			expected: Expected.to_string(),

			actual: Actual.to_string(),

			message: Message.to_string(),
		}
	}

	/// The rendered location of the failure (`$` at the root).
	pub fn Location(&self) -> String { Render_Path(&self.path) }
}

impl Display for CodecError {
	fn fmt(&self, Formatter: &mut Formatter<'_>) -> std::fmt::Result {
		write!(
			Formatter,
			"at {}: expected {}, got {}: {}",
			Render_Path(&self.path),
			self.expected,
			self.actual,
			self.message
		)
	}
}

/// Render a path as `field`, `args[0].name` or `$` at the root.
fn Render_Path(Path: &[String]) -> String {
	let mut Out = String::new();

	for Segment in Path {
		if Segment.starts_with('[') {
			if Out.is_empty() {
				Out.push('$');
			}

			Out.push_str(Segment);
		} else {
			if !Out.is_empty() {
				Out.push('.');
			}

			Out.push_str(Segment);
		}
	}

	if Out.is_empty() { "$".to_string() } else { Out }
}
