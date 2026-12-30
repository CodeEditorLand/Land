//! # Syntactic::TypeScript::Model::Source::Check_All: Check_All

impl super::Struct {

	/// Refuse every patch in one pass.
	///
	/// # Errors
	///
	/// Returns the first collision reason.
	pub fn Check_All(&self, Patches:&[Patch]) -> Result<(), String> {
		let mut Earlier:Vec<String> = Vec::new();

		for Each in Patches {
			self.Check(Each, &Earlier)?;

			Earlier.push(Each.Name.clone());
		}

		Ok(())
	}
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Declare::Patch::Struct as Patch;
