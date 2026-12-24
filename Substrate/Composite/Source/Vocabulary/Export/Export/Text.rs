//! # Composite::Vocabulary::Export::Export::Text: Export::Text

use super::Struct as Export;
use crate::Vocabulary::Dialect::Dialect::Struct as Dialect;
use crate::Vocabulary::Version::Version::Struct as Version;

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
