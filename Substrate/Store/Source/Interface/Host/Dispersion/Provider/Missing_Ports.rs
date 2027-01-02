//! # LibraryStore::Interface::Host::Dispersion::Provider::Missing_Ports: the contract operations a provider does not bind: the named holes

/// The contract operations a provider does not bind: the named holes.
pub fn Fn(
	Contract: &crate::Interface::Host::Declaration::Contract::Type,

	Provider: &Type,
) -> Result<Vec<String>, String> {
	let Bound = Bindings_Of::Fn(Provider)?;

	let mut Out: Vec<String> = Vec::new();

	for Operation in &Contract.Operations {
		if !Bound.iter().any(|(Port, _)| Port == Operation) {
			Out.push(Operation.clone());
		}
	}

	Out.sort();

	Ok(Out)
}

use super::*;
