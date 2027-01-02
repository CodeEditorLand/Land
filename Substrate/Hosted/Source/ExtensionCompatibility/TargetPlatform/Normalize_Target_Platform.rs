//! # Hosted::ExtensionCompatibility::TargetPlatform::Normalize_Target_Platform: normalise one target-platform string to VS Code lowercase spelling

/// Normalise one target-platform string to VS Code's lowercase spelling;
/// `universal`, `undefined`, `unknown` and unsafe values are treated as
/// universal (`None`).
pub fn Fn(Raw: &str) -> Option<String> {
	let Text = Raw.trim().to_lowercase();

	if Text.is_empty()
		|| matches!(Text.as_str(), "universal" | "undefined" | "unknown")
	{
		return None;
	}

	if Text.len() > 64
		|| !Text.chars().all(|Character| {
			Character.is_ascii_alphanumeric()
				|| matches!(Character, '-' | '_' | '.')
		}) {
		return None;
	}

	Some(Text)
}
