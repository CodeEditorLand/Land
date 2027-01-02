//! # Hosted::ExtensionManifest::Activation::Normalized_Activation_Events: union declared and implicit activation events

/// Declared events (with `onUri` rewritten to the extension-scoped form) plus
/// the implicit events, sorted and deduplicated. Empty when the manifest has
/// neither `main` nor `browser`, matching upstream's reader.
pub fn Fn(
	ID: &str,

	Manifest: &Value,

	Implicit: &[String],
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	if !Runnable(Manifest) {
		return Out;
	}

	for Event in Strings(Manifest, "activationEvents") {
		if Event == "onUri" {
			Out.push(format!("onUri:{}", ID.to_ascii_lowercase()));
		} else {
			Out.push(Event);
		}
	}

	Out.extend(Implicit.iter().cloned());

	Out.sort();

	Out.dedup();

	Out
}

use serde_json::Value;

use super::super::Raw::Runnable::Fn as Runnable;
use super::super::Raw::Strings::Fn as Strings;
