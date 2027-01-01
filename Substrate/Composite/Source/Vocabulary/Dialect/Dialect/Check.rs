//! # Composite::Vocabulary::Dialect::Dialect::Check: Dialect::Check

impl Dialect {

	/// Check the descriptor's shape and operation uniqueness.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("dialect has no name"));
		}

		if !self.Name.contains('.') {
			return Err(format!(
				"dialect `{}` has no namespace dot",

				self.Name
			));
		}

		if self.Name.chars().any(char::is_whitespace) {
			return Err(format!("dialect `{}` contains whitespace", self.Name));
		}

		if self.Name.contains('@') || self.Name.contains('|') {
			return Err(format!(
				"dialect `{}` contains a text delimiter",

				self.Name
			));
		}

		if self.Version.is_empty() {
			return Err(format!("dialect `{}` has no version", self.Name));
		}

		if self.Version.chars().any(char::is_whitespace)

			|| self.Version.contains('|')

		{
			return Err(format!(
				"dialect `{}` version contains whitespace or a text delimiter",

				self.Name
			));
		}

		if self.Operations.is_empty() {
			return Err(format!(
				"dialect `{}` declares no operation",

				self.Name
			));
		}

		let mut Seen = bbtree::unsync::BBTreeSet::new();

		for Operation in &self.Operations {
			if Operation.is_empty() {
				return Err(format!(
					"dialect `{}` has an empty operation",

					self.Name
				));
			}

			if Operation.chars().any(char::is_whitespace)

				|| Operation.contains(',')

			{
				return Err(format!(
					"dialect `{}` operation `{Operation}` contains whitespace \
					 or a list delimiter",
					self.Name
				));
			}

			if !Seen.insert(Operation.as_str()) {
				return Err(format!(
					"dialect `{}` repeats operation `{Operation}`",

					self.Name
				));
			}
		}

		Ok(())
	}
}

use super::DialectDialect as Dialect;

use crate::Vocabulary::Version::Version::VersionVersion as Version;
