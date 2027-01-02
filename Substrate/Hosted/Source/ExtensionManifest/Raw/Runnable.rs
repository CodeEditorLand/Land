//! # Hosted::ExtensionManifest::Raw::Runnable: whether the manifest has a runnable entry

/// Whether the manifest has a runnable entry (`main` or `browser`). Upstream
/// returns no activation events at all when both are absent.
pub fn Fn(Manifest: &Value) -> bool {
	["main", "browser"].iter().any(|Key| {
		Manifest.get(*Key).map(|Each| !Each.is_null()).unwrap_or(false)
	})
}

use serde_json::Value;
