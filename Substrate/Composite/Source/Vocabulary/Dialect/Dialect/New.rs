//! # Composite::Vocabulary::Dialect::Dialect::New: Dialect::New

use super::Struct as Dialect;
use crate::Vocabulary::Version::Version::Struct as Version;

impl Dialect {
	/// Build one dialect descriptor.
	pub fn New(Name:&str, Version:&str, Operations:&[&str]) -> Self {
		Self {
			Name:Name.to_string(),

			Version:Version.to_string(),

			Operations:Operations.iter().map(ToString::to_string).collect(),
		}
	}
}
