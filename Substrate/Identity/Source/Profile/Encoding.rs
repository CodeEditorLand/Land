//! # Identity::Profile::Encoding: the sorted canonical bytes of a JSON tree
//!
//! ## Contract
//!
//! - `Fn(Value:&Value) -> Error::Result::ErrorResultType<String>`: writes
//!   compact JSON with object keys sorted, no inter-token whitespace, non-ASCII
//!   string characters as UTF-8, and only null, booleans, portable integers,
//!   strings, arrays and objects with ASCII keys.
//! - `MUST` sort object keys and write non-ASCII string characters as UTF-8
//!   rather than `\u` escapes.
//! - Refuses a non-integer number or an integer outside `+/-(2^53 - 1)` when
//!   writing it (mechanism: `Error::Result::ErrorResultType`).
//! - Refuses a non-ASCII object key when writing an object (mechanism:
//!   `Error::Result::ErrorResultType`).
//!
//! ## Limits
//!
//! - Does not refuse duplicate object keys; `serde_json` collapses them before
//!   the tree reaches this encoder.
//! - Has one compact form; there is no pretty or indented output.
//! - Escapes quotes, backslashes and control characters, but not non-ASCII
//!   characters.
//!
//! Implementation detail: `Portable`, `Write` and `Escape` are used by `Fn`
//! alone.

mod Escape;

mod Portable;

mod Write;

/// The canonical bytes of one JSON tree.
///
/// # Errors
///
/// Returns `Error::IdentityErrorEnum::Refused` for a non-integer number, an
/// integer outside the portable range, or a non-ASCII object key.
pub fn Fn(Value: &Value) -> Error::Result::ErrorResultType<String> {
	let mut Out = String::new();

	Write::Fn(&mut Out, Value)?;

	Ok(Out)
}

use serde_json::Value;

use super::super::Error;
