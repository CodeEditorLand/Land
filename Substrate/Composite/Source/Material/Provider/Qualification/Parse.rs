//! # Composite::Material::Provider::Qualification::Parse: Qualification::Parse

impl Qualification {

	/// Parse a qualification from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Operation, Evidence) = Text.split_once('|')?;

		let Out = Self::New(Operation, Evidence);

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::ProviderQualification as Qualification;
