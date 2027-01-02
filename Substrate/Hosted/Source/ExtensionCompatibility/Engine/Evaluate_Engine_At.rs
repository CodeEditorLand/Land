//! # Hosted::ExtensionCompatibility::Engine::Evaluate_Engine_At: evaluate a manifest engines object against a product version and date

/// Evaluate a manifest's `engines` object against a product version/date,
/// returning typed refusal reasons. An empty product version or a missing
/// `engines.vscode` is treated as compatible so callers that do not know the
/// product version keep the legacy latest-version behaviour.
pub fn Fn(
	Engines: &Value,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> Compatibility {
	let Product = ProductVersion.trim();

	if Product.is_empty() {
		return Compatibility::Compatible;
	}

	let Range = Engines
		.get("vscode")
		.and_then(Value::as_str)
		.or_else(|| Engines.as_str())
		.map(str::trim)
		.unwrap_or("*");

	if Range.is_empty() {
		return Compatibility::Compatible;
	}

	Evaluate_Engine_Range_At(Range, Product, ProductDate)
}

use serde_json::Value;

use super::Evaluate_Engine_Range_At::Fn as Evaluate_Engine_Range_At;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
