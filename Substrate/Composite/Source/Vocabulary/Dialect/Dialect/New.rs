//! # Composite::Vocabulary::Dialect::Dialect::New: Dialect::New

impl Dialect {
	/// Build one dialect descriptor.
	pub fn New(Name: &str, Version: &str, Operations: &[&str]) -> Self {
		Self {
			Name: Name.to_string(),

			Version: Version.to_string(),

			Operations: Operations.iter().map(ToString::to_string).collect(),
		}
	}
}

use super::DialectDialect as Dialect;
use crate::Vocabulary::Version::Version::VersionVersion as Version;
