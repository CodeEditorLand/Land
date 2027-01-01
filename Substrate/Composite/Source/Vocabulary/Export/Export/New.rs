//! # Composite::Vocabulary::Export::Export::New: Export::New

impl Export {
	/// Build one export declaration.
	pub fn New(
		ID: &str,

		Owner: &str,

		Dialect: &str,

		Operation: &str,

		Schema: &str,

		Version: &str,

		Inputs: &[&str],

		Outputs: &[&str],

		Requires: &[&str],

		Provides: &[&str],

		Source: &str,
	) -> Self {
		Self {
			ID: ID.to_string(),

			Owner: Owner.to_string(),

			Dialect: Dialect.to_string(),

			Operation: Operation.to_string(),

			Schema: Schema.to_string(),

			Version: Version.to_string(),

			Inputs: Inputs.iter().map(ToString::to_string).collect(),

			Outputs: Outputs.iter().map(ToString::to_string).collect(),

			Requires: Requires.iter().map(ToString::to_string).collect(),

			Provides: Provides.iter().map(ToString::to_string).collect(),

			Source: Source.to_string(),
		}
	}
}

use super::ExportExport as Export;
use crate::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};
