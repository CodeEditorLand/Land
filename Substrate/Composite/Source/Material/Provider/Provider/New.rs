//! # Composite::Material::Provider::Provider::New: Provider::New

use super::Struct as Provider;
use crate::Material::Provider::Qualification::Struct as Qualification;

impl Provider {
	/// Build a provider from its parts.
	pub fn New(
		Name:&str,

		Operation:&str,

		Implementation:&str,

		Qualification:Qualification,
	) -> Self {
		Self {
			Implementation:Implementation.to_string(),

			Name:Name.to_string(),

			Operation:Operation.to_string(),

			Qualification,
		}
	}
}
