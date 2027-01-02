//! # Hosted::ExtensionCompatibility::Engine::Is_Engine_Compatible_At: whether a manifest engines object accepts a product version and date

/// Whether a manifest's `engines` object accepts `ProductVersion`.
pub fn Fn(
	Engines: &Value,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> bool {
	Evaluate_Engine_At(Engines, ProductVersion, ProductDate).Is_Compatible()
}

use serde_json::Value;

use super::Evaluate_Engine_At::Fn as Evaluate_Engine_At;
