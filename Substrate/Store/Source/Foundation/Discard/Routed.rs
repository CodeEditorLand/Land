//! # LibraryStore::Foundation::Discard::Routed: resolve a router's optional outcome

/// Resolves a router's optional outcome; `None` is an explicit unhandled error.
pub fn Fn(
	Outcome: Option<Result<Value, String>>,

	Command: &str,
) -> Result<Value, String> {
	match Outcome {
		Some(Result) => Result,

		None => Unhandled::Fn(Command),
	}
}

use serde_json::Value;

use super::Unhandled;
