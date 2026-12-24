//! # Composite::Vocabulary::Version::Version::ImplOrd: Ord for Version

use std::cmp::Ordering;

use super::Struct as Version;

impl Ord for Version {
	fn cmp(&self, Other:&Self) -> Ordering { self.Key().cmp(&Other.Key()) }
}
