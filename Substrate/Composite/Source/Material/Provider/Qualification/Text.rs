//! # Composite::Material::Provider::Qualification::Text: Qualification::Text

impl Qualification {

	/// The qualification's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}|{}", self.Operation, self.Evidence)
	}
}

use super::ProviderQualification as Qualification;
