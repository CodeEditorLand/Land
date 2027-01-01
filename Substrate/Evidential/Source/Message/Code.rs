//! # Evidential::Message::Code: check a stable error code

/// Check a stable `Land.Owner.Domain.Condition` error code.
pub fn Fn(Code: &str) -> Result<(), String> {
	let Segments: Vec<&str> = Code.split('.').collect();

	if Segments.len() < 3 {
		return Err(format!(
			"code `{Code}` needs at least `Land.Owner.Condition`"
		));
	}

	if Segments[0] != "Land" {
		return Err(format!("code `{Code}` must start with `Land.`"));
	}

	for Segment in Segments {
		if Segment.is_empty() {
			return Err(format!("code `{Code}` has an empty segment"));
		}
	}

	Ok(())
}
