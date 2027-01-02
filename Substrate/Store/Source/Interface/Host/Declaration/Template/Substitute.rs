//! # LibraryStore::Interface::Host::Declaration::Template::Substitute: derive a `HostSubstitution` row from two host templates of the same contract: the swap is admitted only when the target binds every port

/// Derive a `HostSubstitution` row from two host templates of the same
/// contract: the swap is admitted only when the target binds every port the
/// source declares; the verification names the shared ports.
pub fn Fn(
	From: &Type,

	To: &Type,
) -> Result<crate::Interface::Host::Dispersion::Substitution::Type, String> {
	if From.Contract != To.Contract {
		return Err(format!(
			"template `{}` contract `{}` != `{}` contract `{}`",
			To.ID, To.Contract, From.ID, From.Contract
		));
	}

	let Missing: Vec<&str> = From
		.Ports
		.iter()
		.filter(|Port| Binding_For::Fn(To, Port).is_none())
		.map(|Port| Port.as_str())
		.collect();

	S!(Guard(
		Missing.is_empty(),
		format!(
			"template `{}` does not bind ports: {}",
			To.ID,
			Missing.join(", ")
		)
	));

	let mut Out = crate::Interface::Host::Dispersion::Substitution::Type {
		Contract: From.Contract.clone(),

		Digest: String::new(),

		From: From.Host.clone(),

		ID: format!("{}~{}", From.ID, To.Host),

		State: String::from("Active"),

		To: To.Host.clone(),

		Verification: format!("ports:{}", From.Ports.join(",")),
	};

	Out.Digest =
		crate::Interface::Host::Dispersion::Substitution::Digest_For::Fn(&Out);

	Ok(Out)
}

use super::*;
