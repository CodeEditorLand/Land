//! # Syntactic::TypeScript::Model::Source::Check: Check

/// Refuses one patch that collides with the source or with an earlier
/// generated patch.
///
/// # Errors
///
/// Returns the symbol or schema collision reason.
pub fn Fn(
	Source:&super::ModelSourceRow,

	Patch:&Patch,

	Earlier:&[String],
) -> Result<(), String> {

	if Earlier.iter().any(|Each| Each == &Patch.Body.Name) {
		return Err(format!(
			"duplicate generated declaration `{}`",

			Patch.Body.Name
		));
	}

	if let Some(Each) = super::Find::Fn(Source, &Patch.Body.Name) {
		if !Each.Body.Kind.Value() {
			return Err(format!(
				"symbol collision: `{}` is already a {}",

				Patch.Body.Name,

				Each.Body.Kind.Text()
			));
		}
	}

	Patch.Body.Value.Check(&Patch.Body.Name)?;

	Ok(())
}

use crate::TypeScript::Model::Declare::Patch::DeclarePatch as Patch;
