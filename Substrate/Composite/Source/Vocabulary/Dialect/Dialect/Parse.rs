//! # Composite::Vocabulary::Dialect::Dialect::Parse: Dialect::Parse

impl Dialect {
	/// Parse one descriptor from its single-line text form.
	pub fn Parse(Text: &str) -> Option<Self> {
		let (Left, Operations) = Text.split_once('|')?;

		let (Name, Version) = Left.split_once('@')?;

		if Operations.is_empty() {
			return None;
		}

		let Out = Self {
			Name: Name.to_string(),

			Version: Version.to_string(),

			Operations: Operations
				.split(',')
				.map(ToString::to_string)
				.collect(),
		};

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::DialectDialect as Dialect;
use crate::Vocabulary::Version::Version::VersionVersion as Version;
