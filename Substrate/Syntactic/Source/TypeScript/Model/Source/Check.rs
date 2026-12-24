//! # Syntactic::TypeScript::Model::Source::Check: Check

use std::collections::BTreeSet;

use crate::TypeScript::Model::Value::Enum as Value;
use crate::TypeScript::Model::Declare::Kind::Enum as Kind;
use crate::TypeScript::Model::Declare::Patch::Struct as Patch;

impl super::Struct {
	/// Refuse one patch that collides with the source or with an earlier
	/// generated patch.
	///
	/// # Errors
	///
	/// Returns the symbol or schema collision reason.
	pub fn Check(&self, Patch:&Patch, Earlier:&[String]) -> Result<(), String> {
		if Earlier.iter().any(|Each| Each == &Patch.Name) {
			return Err(format!(
				"duplicate generated declaration `{}`",
				Patch.Name
			));
		}

		if let Some(Each) = self.Find(&Patch.Name) {
			if !Each.Kind.Value() {
				return Err(format!(
					"symbol collision: `{}` is already a {}",
					Patch.Name,
					Each.Kind.Text()
				));
			}
		}

		Patch.Value.Check(&Patch.Name)?;

		Ok(())
	}
}
