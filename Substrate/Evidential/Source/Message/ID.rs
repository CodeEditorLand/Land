//! # Evidential::Message::ID: check a kebab-case message id

/// Check a kebab-case message id.
pub fn Fn(ID:&str) -> Result<(), String> {
	if ID.is_empty() {
		return Err(String::from("message id is empty"));
	}

	if ID.starts_with('-') || ID.ends_with('-') || ID.contains("--") {
		return Err(format!("message id `{ID}` has an empty word"));
	}

	if !ID.chars().all(|Each| {
		Each.is_ascii_lowercase() || Each.is_ascii_digit() || Each == '-'
	}) {
		return Err(format!(
			"message id `{ID}` must be lowercase kebab-case"
		));
	}

	Ok(())
}
