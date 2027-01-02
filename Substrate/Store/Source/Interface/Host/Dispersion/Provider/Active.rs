//! # LibraryStore::Interface::Host::Dispersion::Provider::Active: the one active provider for a contract, or a refusal naming the absence or the ambiguity

/// The one active provider for a contract, or a refusal naming the absence or
/// the ambiguity.
pub fn Fn<'a>(
	Contract: &str,

	Providers: &'a [Type],
) -> Result<&'a Type, String> {
	let Active: Vec<&Type> = Providers
		.iter()
		.filter(|Each| Each.Contract == Contract && Each.State == "Active")
		.collect();

	match Kernel::Identity::Unique::Fn(
		&Active,
		|Each| Each.ID.as_str(),
		&format!("contract `{Contract}`"),
		"active providers",
	)? {
		Some(One) => Ok(*One),

		None => {
			Err(format!("no active host provider for contract `{Contract}`"))
		},
	}
}

use super::*;
