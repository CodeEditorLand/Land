//! # Composite::Vocabulary::Version::Version::ImplPartialOrd: PartialOrd for Version

impl PartialOrd for Version {

	fn partial_cmp(&self, Other:&Self) -> Option<Ordering> {
		Some(self.cmp(Other))
	}
}

use std::cmp::Ordering;

use super::VersionVersion as Version;
