//! # Syntactic::TypeScript::Emit::HTML_JSON: JSON safe for HTML script blocks

/// Serialize JSON, then escape characters that could close an HTML script or
/// break a JavaScript string literal.
///
/// # Errors
///
/// Returns `Fault::Serialize` when the serializer refuses the value.
pub fn Fn<T: Serialize>(Value: &T) -> Result<String, Fault> {
	let JSON = JSON::Fn(Value)?;

	let mut Out = String::with_capacity(JSON.len());

	for Character in JSON.chars() {
		match Character {
			'<' => Out.push_str("\\u003c"),

			'>' => Out.push_str("\\u003e"),

			'&' => Out.push_str("\\u0026"),

			'\u{2028}' => Out.push_str("\\u2028"),

			'\u{2029}' => Out.push_str("\\u2029"),

			Each => Out.push(Each),
		}
	}

	Ok(Out)
}

use serde::Serialize;

use crate::TypeScript::Emit::{Fault::EmitFaultEnum as Fault, JSON};
