//! # Hosted::ExtensionCompatibility::Version::Is_Semver_Identifier: whether one prerelease or build identifier uses semver identifier characters

pub(super) fn Fn(Part: &str) -> bool {
	Part.bytes().all(|Byte| Byte.is_ascii_alphanumeric() || Byte == b'-')
}
