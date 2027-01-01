//! # Composite::Material::Provider::Empty::ImplValue_Provider: Value_Provider for Empty

impl Value_Provider for Empty {

	fn Provide(&self, _Key:&str) -> Option<String> { None }
}

use super::ProviderEmpty as Empty;

use crate::Material::Provider::Value_Provider::ProviderValue_Provider as Value_Provider;
