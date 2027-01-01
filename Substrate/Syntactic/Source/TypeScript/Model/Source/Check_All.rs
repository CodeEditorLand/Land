//! # Syntactic::TypeScript::Model::Source::Check_All: Check_All

/// Refuses every patch in one pass.
///
/// # Errors
///
/// Returns the first collision reason.
pub fn Fn(
	Source: &super::ModelSourceRow,

	Patches: &[Patch],
) -> Result<(), String> {
	let mut Earlier: Vec<String> = Vec::new();

	for Each in Patches {
		super::Check::Fn(Source, Each, &Earlier)?;

		Earlier.push(Each.Body.Name.clone());
	}

	Ok(())
}

use crate::TypeScript::Model::Declare::Patch::DeclarePatch as Patch;
