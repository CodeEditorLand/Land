//! # Composite::Material::Provider::Provider::Check: Provider::Check

impl Provider {

	/// Check that the provider is named, implements a real Operation and is
	/// qualified for that same Operation.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("provider has no name"));
		}

		if self.Implementation.is_empty() {
			return Err(format!(
				"provider `{}` names no implementation",

				self.Name
			));
		}

		self.Qualification.Check()?;

		if self.Qualification.Operation != self.Operation {
			return Err(format!(
				"provider `{}` implements `{}` but is qualified for `{}`",

				self.Name, self.Operation, self.Qualification.Operation
			));
		}

		Ok(())
	}
}

use super::Struct as Provider;

use crate::Material::Provider::Qualification::Struct as Qualification;
