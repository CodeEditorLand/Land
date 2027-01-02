//! # Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_From_File_Name: the platform encoded in a VSIX file name stem

/// The platform encoded in a VSIX file name stem: gallery cache
/// `<publisher>.<name>-<version>@<platform>` or VS Code's download
/// `<publisher>.<name>-<version>-<platform>`.
pub fn Fn(Stem: &str) -> Option<String> {
	if let Some((_, Platform)) = Stem.rsplit_once('@') {
		if let Some(Platform) = Normalize_Target_Platform(Platform) {
			return Some(Platform);
		}
	}

	for (Index, _) in Stem.match_indices('-') {
		let Candidate = Stem.get(Index + 1..)?;

		let Platform = match Normalize_Target_Platform(Candidate) {
			Some(Platform) => Platform,

			None => continue,
		};

		if ["win32-", "linux-", "darwin-", "alpine-", "freebsd-", "web"]
			.iter()
			.any(|Prefix| Platform.starts_with(*Prefix))
		{
			return Some(Platform);
		}
	}

	None
}

use super::Normalize_Target_Platform::Fn as Normalize_Target_Platform;
