//! # Composite::Material::Provider::Provider::Text: Provider::Text

impl Provider {

	/// The provider's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|{}|{}|{}",

			self.Name,

			self.Operation,

			self.Implementation,

			self.Qualification.Text()
		)
	}
}

use super::ProviderProvider as Provider;

use crate::Material::Provider::Qualification::ProviderQualification as Qualification;
