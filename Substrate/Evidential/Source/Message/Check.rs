//! # Evidential::Message::Check: check a message fragment

/// Check a message fragment: non-empty, one line, no trailing period, no
/// `FATAL:` or `Cannot X.` drift.
pub fn Fn(Text: &str) -> Result<(), String> {
	if Text.is_empty() {
		return Err(String::from("message is empty"));
	}

	if !Single_Line::Fn(Text) {
		return Err(String::from(
			"message contains a tab, newline or carriage return",
		));
	}

	if Text.ends_with('.') {
		return Err(String::from("message ends with a period"));
	}

	if Text.starts_with("FATAL:") {
		return Err(String::from("message uses the FATAL: prefix"));
	}

	if Text.starts_with("Cannot ") {
		return Err(String::from("message uses the `Cannot X.` form"));
	}

	Ok(())
}

use crate::Field::Single_Line;
