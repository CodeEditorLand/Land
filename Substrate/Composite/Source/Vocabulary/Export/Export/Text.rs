//! # Composite::Vocabulary::Export::Export::Text: Export::Text

impl Export {

	/// The declaration's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|{}|{}|{}|{}|{}|i:{}|o:{}|r:{}|p:{}|s:{}",

			self.ID,

			self.Owner,

			self.Dialect,

			self.Operation,

			self.Schema,

			self.Version,

			self.Inputs.join(","),

			self.Outputs.join(","),

			self.Requires.join(","),

			self.Provides.join(","),

			self.Source
		)
	}
}

use super::ExportExport as Export;

use crate::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};
