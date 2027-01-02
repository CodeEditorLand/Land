//! # Hosted::JSON::ReadOptional: read a JSON file, `None` on failure
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Option<Value>`: `None` when unreadable or malformed
//!   (mechanism: `Option`).
//! - `MUST` read through `File::Read_Optional` (mechanism:
//!   `File::Read_Optional`).
//!
//! ## Limits
//!
//! - Swallows the failure reason; callers that need it use `Read::Fn`.
//! - No schema validation.

/// Reads and parses a JSON file, returning `None` when unreadable or malformed.
pub fn Fn(Path: &Path) -> Option<Value> {
	let Text = crate::File::Reads::ReadOptional::Fn(Path)?;

	serde_json::from_str(&Text).ok()
}

use std::path::Path;

use serde_json::Value;
