//! # LibraryStore::Interface::Host::Dispersion::Override::Resolve: resolve one port with overrides first: the highest-precedence override naming an active provider wins, else the active provider's binding

/// Resolve one port with overrides first: the highest-precedence override for
/// `(Contract, Port)` wins when it names an active provider; otherwise the
/// active provider's binding is used. Returns `(provider id, expression)`.
pub fn Fn(
	Contract: &str,

	Port: &str,

	Overrides: &[Type],

	Providers: &[crate::Interface::Host::Dispersion::Provider::Type],
) -> Result<(String, String), String> {
	let Matches: Vec<&Type> = Overrides
		.iter()
		.filter(|Each| Each.Contract == Contract && Each.Port == Port)
		.collect();

	if Matches.is_empty() {
		let Provider =
			crate::Interface::Host::Dispersion::Provider::Active::Fn(
				Contract, Providers,
			)?;

		let Expr = crate::Interface::Host::Dispersion::Provider::Binding::Fn(
			Provider, Port,
		)?;

		return Ok((Provider.ID.clone(), Expr));
	}

	let Top = Matches.iter().map(|Each| Each.Precedence).max().unwrap_or(0);

	let Winners: Vec<&Type> =
		Matches.iter().filter(|Each| Each.Precedence == Top).copied().collect();

	let One = Kernel::Identity::Unique::Fn(
		&Winners,
		|Each| Each.ID.as_str(),
		&format!("port `{Port}` of `{Contract}`"),
		&format!("overrides at precedence {Top}"),
	)?
	.ok_or_else(|| {
		format!(
			"port `{Port}` of `{Contract}` has no override at precedence {Top}"
		)
	})?;

	let Provider = Providers
		.iter()
		.find(|Each| Each.ID == One.Provider)
		.ok_or_else(|| {
			format!(
				"host override `{}` names absent provider `{}`",
				One.ID, One.Provider
			)
		})?;

	if Provider.State != "Active" {
		return Err(format!(
			"host override `{}` names provider `{}` which is {}",
			One.ID, Provider.ID, Provider.State
		));
	}

	let Expr = crate::Interface::Host::Dispersion::Provider::Binding::Fn(
		Provider, Port,
	)?;

	Ok((Provider.ID.clone(), Expr))
}

use super::*;
