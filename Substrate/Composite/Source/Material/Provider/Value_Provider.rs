//! # Composite::Material::Provider::Value_Provider: Value_Provider

/// A pure value provider: supplies named values to a material or assembly.
pub trait ProviderValue_Provider {
	/// Provide one named value, when present.
	fn Provide(&self, Key: &str) -> Option<String>;
}
