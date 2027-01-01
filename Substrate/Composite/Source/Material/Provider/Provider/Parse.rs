//! # Composite::Material::Provider::Provider::Parse: Provider::Parse

impl Provider {

	/// Parse a provider from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split('|');

		let Name = Parts.next()?;

		let Operation = Parts.next()?;

		let Implementation = Parts.next()?;

		let Qualification = Qualification::Parse(&format!(
			"{}|{}",

			Parts.next()?,

			Parts.next()?
		))?;

		if Parts.next().is_some() {
			return None;
		}

		let Out = Self::New(Name, Operation, Implementation, Qualification);

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::ProviderProvider as Provider;

use crate::Material::Provider::Qualification::ProviderQualification as Qualification;
