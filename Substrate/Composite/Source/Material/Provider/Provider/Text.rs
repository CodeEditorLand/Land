//! # Composite::Material::Provider::Provider::Text: Provider::Text

use super::Struct as Provider;
use crate::Material::Provider::Qualification::Struct as Qualification;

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
