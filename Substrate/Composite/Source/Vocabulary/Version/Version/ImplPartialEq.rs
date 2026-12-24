//! # Composite::Vocabulary::Version::Version::ImplPartialEq: PartialEq for Version

use super::Struct as Version;

impl PartialEq for Version {
	fn eq(&self, Other:&Self) -> bool { self.Key() == Other.Key() }
}
