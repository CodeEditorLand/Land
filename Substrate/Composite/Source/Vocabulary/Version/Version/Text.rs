//! # Composite::Vocabulary::Version::Version::Text: Version::Text

impl Version {

	/// The version's canonical text form.
	pub fn Text(&self) -> String {
		match self.Patch {
			Some(Patch) => format!("{}.{}.{}", self.Major, self.Minor, Patch),

			None => format!("{}.{}", self.Major, self.Minor),
		}
	}
}

use super::VersionVersion as Version;
