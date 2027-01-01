//! # Composite::Vocabulary::Export::Export::Check: Export::Check

impl Export {

	/// Check that the declaration names its owner, dialect, operation, schema,
	/// version, source and lists without empty or duplicate entries.
	pub fn Check(&self) -> Result<(), String> {
		for (Field, Value) in [
			("id", &self.ID),

			("owner", &self.Owner),

			("dialect", &self.Dialect),

			("operation", &self.Operation),

			("schema", &self.Schema),

			("version", &self.Version),

			("source", &self.Source),
		] {
			if Value.is_empty() {
				return Err(format!("export has no {Field}"));
			}

			if Value.contains('\n')

				|| Value.contains('\r')

				|| (Field != "source" && Value.contains('|'))

			{
				return Err(format!("export has a delimiter in its {Field}"));
			}
		}

		let Head = format!("{}/", self.Owner);

		if !self.ID.starts_with(&Head) || self.ID.len() == Head.len() {
			return Err(format!(
				"export id `{}` is not `{}<name>`",

				self.ID, Head
			));
		}

		if !self.Dialect.contains('.') {
			return Err(format!(
				"export `{}` dialect `{}` has no namespace dot",

				self.ID, self.Dialect
			));
		}

		if self.Dialect.chars().any(char::is_whitespace)

			|| self.Operation.chars().any(char::is_whitespace)

		{
			return Err(format!(
				"export `{}` dialect or operation contains whitespace",

				self.ID
			));
		}

		Self::Check_List(&self.ID, "input", &self.Inputs)?;

		Self::Check_List(&self.ID, "output", &self.Outputs)?;

		Self::Check_List(&self.ID, "requirement", &self.Requires)?;

		Self::Check_List(&self.ID, "provider", &self.Provides)?;

		Ok(())
	}
}

use super::ExportExport as Export;

use crate::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Predicate::Match::Prefix::MatchPrefix as Prefix,
	Version::Version::VersionVersion as Version,
};
