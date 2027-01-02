//! # LibraryStore::Build::Freeze::Field_Of: the product field a `Product*` env key names, or `None` for a key that is not a product field (`ProductFlavor` names the variant)

/// The product field a `Product*` env key names, or `None` for a key that is
/// not a product field (`ProductFlavor` names the variant).
pub(super) fn Fn(Key: &str) -> Option<&'static str> {
	match Key {
		"ProductVersion" => Some("version"),

		"ProductCommit" => Some("commit"),

		"ProductQuality" => Some("quality"),

		"ProductNameShort" => Some("nameShort"),

		"ProductNameLong" => Some("nameLong"),

		"ProductApplicationName" => Some("applicationName"),

		"ProductDataFolderName" => Some("dataFolderName"),

		"ProductSharedDataFolderName" => Some("sharedDataFolderName"),

		"ProductURLProtocol" => Some("urlProtocol"),

		"ProductServerApplicationName" => Some("serverApplicationName"),

		"ProductEmbedderIdentifier" => Some("embedderIdentifier"),

		_ => None,
	}
}

use super::*;
