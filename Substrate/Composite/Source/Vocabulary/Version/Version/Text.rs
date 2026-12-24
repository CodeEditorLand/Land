//! # Composite::Vocabulary::Version::Version::Text: Version::Text

use super::Struct as Version;

impl Version {
	/// The version's canonical text form.
	pub fn Text(&self) -> String {
		match self.Patch {
			Some(Patch) => format!("{}.{}.{}", self.Major, self.Minor, Patch),

			None => format!("{}.{}", self.Major, self.Minor),
		}
	}
}
