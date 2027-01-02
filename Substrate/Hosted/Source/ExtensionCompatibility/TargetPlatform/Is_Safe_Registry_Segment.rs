//! # Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment: whether one registry path segment is safe in a URL path and cache filename

/// Whether one registry path segment is safe to place in a URL path and a
/// cache filename: non-empty, not a dot segment, ASCII alphanumerics plus
/// `-_.+`, no separators, whitespace or control characters.
pub fn Fn(Text: &str) -> bool {
	if Text.is_empty() || Text.len() > 128 || Text == "." || Text == ".." {
		return false;
	}

	Text.chars().all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '-' | '_' | '.' | '+')
	})
}
