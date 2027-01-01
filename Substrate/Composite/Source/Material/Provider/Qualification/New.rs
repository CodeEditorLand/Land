//! # Composite::Material::Provider::Qualification::New: Qualification::New

impl Qualification {
	/// Build a qualification for one operation and its evidence.
	pub fn New(Operation: &str, Evidence: &str) -> Self {
		Self {
			Evidence: Evidence.to_string(),

			Operation: Operation.to_string(),
		}
	}
}

use super::ProviderQualification as Qualification;
