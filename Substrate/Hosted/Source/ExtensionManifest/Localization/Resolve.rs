//! # Hosted::ExtensionManifest::Localization::Resolve: replace %key% values anywhere in the manifest tree

/// Replace `%key%` string values anywhere in the manifest tree, leaving an
/// unknown key or a non-string message unchanged.
pub fn Fn(Value: &mut Value, NLS: &Map<String, Value>) {
	let mut Replaced = 0u32;

	let mut Unresolved = 0u32;

	ResolveCounted(Value, NLS, &mut Replaced, &mut Unresolved);
}

use serde_json::{Map, Value};

use super::ResolveCounted::Fn as ResolveCounted;
