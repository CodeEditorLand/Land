//! # Composite::Material::Provider::Qualification::Parse: Qualification::Parse

use super::Struct as Qualification;

impl Qualification {
	/// Parse a qualification from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Operation, Evidence) = Text.split_once('|')?;

		let Out = Self::New(Operation, Evidence);

		Out.Check().ok()?;

		Some(Out)
	}
}
