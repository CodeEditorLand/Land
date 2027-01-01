//! # Composite::Vocabulary::Version::Version::ImplPartialEq: PartialEq for Version

impl PartialEq for Version {
	fn eq(&self, Other: &Self) -> bool { self.Key() == Other.Key() }
}

use super::VersionVersion as Version;
