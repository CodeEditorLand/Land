//! # Hosted::ExtensionCompatibility::VSIX::Is_Safe_Pin_Segment: whether a value is one safe product-pin segment

/// Whether `Value` is one safe product-pin segment: non-empty ASCII letters,
/// digits, `.`, `-` or `_`, and not `.` or `..`.
pub fn Fn(Value: &str) -> bool {
	!Value.is_empty()
		&& Value != "."
		&& Value != ".."
		&& Value.bytes().all(|Byte| {
			Byte.is_ascii_alphanumeric()
				|| Byte == b'.'
				|| Byte == b'-'
				|| Byte == b'_'
		})
}
