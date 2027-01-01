//! # Composite::Vocabulary::Version::Version::ImplOrd: Ord for Version

impl Ord for Version {

	fn cmp(&self, Other:&Self) -> Ordering { self.Key().cmp(&Other.Key()) }
}

use std::cmp::Ordering;

use super::VersionVersion as Version;
