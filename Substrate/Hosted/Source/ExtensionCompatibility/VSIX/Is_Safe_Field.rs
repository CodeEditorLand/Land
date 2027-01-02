//! # Hosted::ExtensionCompatibility::VSIX::Is_Safe_Field: whether one VSIX manifest field is safe to become part of an install path

/// Whether one VSIX manifest field is safe to become part of an install path:
/// non-empty, unpadded, not a dot segment, no control/reserved characters,
/// at most 200 bytes and not ending with a dot.
pub fn Fn(Value: &str) -> bool {
	if Value.is_empty()
		|| Value.trim() != Value
		|| Value == "."
		|| Value == ".."
	{
		return false;
	}

	if Value.chars().any(|Character| {
		Character.is_control()
			|| matches!(
				Character,
				'/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
			)
	}) {
		return false;
	}

	!(Value.len() > 200 || Value.ends_with('.'))
}
