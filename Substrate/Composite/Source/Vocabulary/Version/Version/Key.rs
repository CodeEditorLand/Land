//! # Composite::Vocabulary::Version::Version::Key: Version::Key

impl Version {

	/// The comparison key; an absent patch is equivalent to `0`.
	pub(super) fn Key(&self) -> (u32, u32, u32) {
		(self.Major, self.Minor, self.Patch.unwrap_or(0))
	}
}

use super::VersionVersion as Version;
