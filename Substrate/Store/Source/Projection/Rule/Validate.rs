//! # LibraryStore::Projection::Rule::Validate: write-time validation of one rule row
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Rule>) -> Result`: a rule MUST name an id, target, kind and
//!   at least one input; a kind outside `All`, `Any`, `Not`, `Implies`,
//!   `Unless` MUST be refused.
//! - `Not` MUST take exactly one input and `Implies`/`Unless` exactly two;
//!   `Digest` MUST match `Rule::Digest::Fn` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure over the row; the store path is unused by this rule.
//! - Cohesive gate: one validation closure, shared by write and `Consistent`.

/// Validate one rule row at write.
pub fn Fn(
	_Store:&std::path::Path,

	Each:&crate::Projection::Rule::Type,
) -> Result<(), String> {

	Operational::Seal::Require::Fn(
		"a rule",

		&[("Id", &Each.ID), ("Target", &Each.Target), ("Kind", &Each.Kind)],
	)?;

	Operational::Seal::One_Of::Fn(
		"rule",

		&Each.ID,

		"kind",

		&Each.Kind,

		&["All", "Any", "Not", "Implies", "Unless"],
	)?;

	if Each.Inputs.is_empty() {
		return Err(format!("rule `{}` names no input rail", Each.ID));
	}

	let Needed = match Each.Kind.as_str() {
		"Not" => Some(1),

		"Implies" | "Unless" => Some(2),

		_ => None,
	};

	if let Some(Needed) = Needed {
		if Each.Inputs.len() != Needed {
			return Err(format!(
				"rule `{}` kind `{}` needs {Needed} input(s), got {}",

				Each.ID,

				Each.Kind,

				Each.Inputs.len()
			));
		}
	}

	Operational::Seal::Sealed::Fn(
		"rule",

		&Each.ID,

		&Each.Digest,

		&crate::Projection::Rule::Digest::Fn(Each),
	)?;

	Ok(())
}
