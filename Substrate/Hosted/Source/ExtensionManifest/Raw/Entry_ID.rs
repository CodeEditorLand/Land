//! # Hosted::ExtensionManifest::Raw::Entry_ID: the primary identifier of one contributes entry value

/// Extract the primary identifier of one contributes entry value.
pub fn Fn(Entry: &Value) -> String {
	if let Some(Text) = Entry.as_str() {
		return Text.to_string();
	}

	for Key in [
		"id",
		"command",
		"viewType",
		"type",
		"name",
		"vendor",
		"language",
		"key",
		"title",
		"label",
		"path",
		"scopeName",
	] {
		if let Some(Text) = Text(Entry, Key) {
			return Text;
		}
	}

	String::new()
}

use serde_json::Value;

use super::Text::Fn as Text;
