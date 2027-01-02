//! # Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_From_Folder: the platform encoded in an extension folder name

/// The platform encoded in an extension folder name
/// (`<publisher>.<name>-<version>-<platform>`), when the folder carries one.
pub fn Fn(
	FolderName: &str,

	Identifier: &str,

	Version: &str,
) -> Option<String> {
	if Identifier.is_empty() || Version.is_empty() {
		return None;
	}

	let Prefix = format!("{Identifier}-{Version}-");

	if FolderName.len() <= Prefix.len() {
		return None;
	}

	if !FolderName.get(..Prefix.len())?.eq_ignore_ascii_case(&Prefix) {
		return None;
	}

	Normalize_Target_Platform(FolderName.get(Prefix.len()..)?)
}

use super::Normalize_Target_Platform::Fn as Normalize_Target_Platform;
