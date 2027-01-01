//! # Hosted::JSON::Field::Strings: the array of strings under one key
//!
//! ## Contract
//!
//! - `Fn(<Value>, <Key>) -> Vec<String>`: the array of strings under `Key`,
//!   empty when missing or mistyped.
//!
//! ## Limits
//!
//! - Non-string items are skipped.

/// The array of strings under `Key`, empty when missing or mistyped.
pub fn Fn(Value: &Value, Key: &str) -> Vec<String> {
	Value.get(Key).map(super::Strings_Of::Fn).unwrap_or_default()
}

use serde_json::Value;
