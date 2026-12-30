//! # Composite::Vocabulary::Dialect::Dialect::Text: Dialect::Text

impl Dialect {

	/// The descriptor's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}@{}|{}", self.Name, self.Version, self.Operations.join(","))
	}
}

use super::Struct as Dialect;

use crate::Vocabulary::Version::Version::Struct as Version;
