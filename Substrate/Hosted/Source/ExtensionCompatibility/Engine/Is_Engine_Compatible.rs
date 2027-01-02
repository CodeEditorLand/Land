//! # Hosted::ExtensionCompatibility::Engine::Is_Engine_Compatible: whether a manifest engines object accepts a product version

/// `Is_Engine_Compatible_At` without the product-date check.
pub fn Fn(Engines: &Value, ProductVersion: &str) -> bool {
	Is_Engine_Compatible_At(Engines, ProductVersion, None)
}

use serde_json::Value;

use super::Is_Engine_Compatible_At::Fn as Is_Engine_Compatible_At;
