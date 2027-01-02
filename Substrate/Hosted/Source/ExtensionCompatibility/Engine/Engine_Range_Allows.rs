//! # Hosted::ExtensionCompatibility::Engine::Engine_Range_Allows: whether an engines.vscode range accepts a product version

/// `Engine_Range_Allows_At` without the product-date check.
pub fn Fn(Range: &str, ProductVersion: &str) -> bool {
	Engine_Range_Allows_At(Range, ProductVersion, None)
}

use super::Engine_Range_Allows_At::Fn as Engine_Range_Allows_At;
