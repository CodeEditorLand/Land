//! # LibraryStore::Interface::Host::Dispersion::Substitution::Current: the active substitution for one contract, if exactly one is active; two active swaps refuse by name

/// The active substitution for one contract, if exactly one is active; two
/// active swaps refuse by name.
pub fn Fn<'a>(
	Contract: &str,

	Substitutions: &'a [Type],
) -> Result<Option<&'a Type>, String> {
	let Active: Vec<&Type> = Substitutions
		.iter()
		.filter(|Each| Each.Contract == Contract && Each.State == "Active")
		.collect();

	Ok(Kernel::Identity::Unique::Fn(
		&Active,
		|Each| Each.ID.as_str(),
		&format!("contract `{Contract}`"),
		"active substitutions",
	)?
	.copied())
}

use super::*;
