//! # Composite::Vocabulary::Version::Version::Check: Version::Check

impl Version {

	/// Check that the version's text round-trips through `Parse`.
	pub fn Check(&self) -> Result<(), String> {
		let Text = self.Text();

		match Self::Parse(&Text) {
			Some(Parsed)

				if Parsed.Major == self.Major
					&& Parsed.Minor == self.Minor
					&& Parsed.Patch == self.Patch =>
			{
				Ok(())
			},

			_ => Err(format!("version `{Text}` does not round-trip")),
		}
	}
}

use super::VersionVersion as Version;
