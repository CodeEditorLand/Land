//! # Composite::Vocabulary::Version::Version::New: Version::New

use super::Struct as Version;

impl Version {
	/// Build one version from its numeric components.
	pub fn New(Major:u32, Minor:u32, Patch:Option<u32>) -> Self {
		Self { Major, Minor, Patch }
	}
}
