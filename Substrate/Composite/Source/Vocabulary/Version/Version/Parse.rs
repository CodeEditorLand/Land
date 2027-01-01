//! # Composite::Vocabulary::Version::Version::Parse: Version::Parse

impl Version {

	/// Parse a canonical `major.minor[.patch]` version.
	///
	/// Components are ASCII decimal digits without a leading zero (except `0`),
	/// and each must fit in a `u32`.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split('.');

		let Major = Parse_Part(Parts.next()?)?;

		let Minor = Parse_Part(Parts.next()?)?;

		let Patch = match Parts.next() {
			Some(Part) => Some(Parse_Part(Part)?),

			None => None,
		};

		if Parts.next().is_some() {
			return None;
		}

		Some(Self::New(Major, Minor, Patch))
	}
}

use super::VersionVersion as Version;

use crate::Vocabulary::Version::Parse_Part::Fn as Parse_Part;
