//! # Store::Host_Override: a per-port overload of a host provider binding
//!
//! ## Contract
//!
//! - `Host_Override` rows `{ Id, Contract, Port, Host, Provider, Precedence,
//!   Guard, Derivation, Digest }` MUST override one port with a guarded
//!   provider binding ordered by `Precedence`; rows are self-sealing.
//! - An override without id, contract, port, host or provider, a port outside
//!   `HostContract::Ports`, zero precedence, an unknown host/contract/provider
//!   or a mismatched digest MUST be refused.
//!
//! ## Limits
//!
//! - `Resolve` picks the highest-precedence applicable override, then the
//!   active provider.
//! - An override is a row, not a branch in emitted code; two active overrides
//!   at the top precedence or a mismatched digest are refused.

Family! {

	Host_Override,

	Schema: "Land.Knowledge.HostOverride/dev",

	Table: Host_Override,

	Title: "HostOverrides",

	Projection: "host_overrides",

	Key_Mode: Summary,

	Field {
		/// Stable override id (`Tauri/Clipboard/macOS`).
		Id: String,

		/// The `Host_Contract` id it overrides.
		Contract: String,

		/// The port it overrides (`Clipboard`, ...).
		Port: String,

		/// The host the override applies to (`Tauri`, ...).
		Host: String,

		/// The provider that supplies the binding.
		Provider: String,

		/// Higher wins; two at the same top precedence refuse.
		Precedence: u32,

		/// A `Define` expression; empty means unconditional.
		Guard: String,

		/// What produced this row.
		Derivation: String,

		/// SHA-256 over `Id|Contract|Port|Host|Provider|Precedence|Guard`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a host override",

			&[
				("Id", &Each.Id),

				("Contract", &Each.Contract),

				("Port", &Each.Port),

				("Host", &Each.Host),

				("Provider", &Each.Provider),
			],
		)?;

		if Each.Precedence == 0 {
			return Err(format!(
				"host override `{}` needs a precedence above zero",

				Each.Id
			));
		}

		S!(Guard(
			crate::Host::Contract::Ports.contains(&Each.Port.as_str()),

			format!(
				"host override `{}` names unknown port `{}`",

				Each.Id, Each.Port
			)
		));

		let Known_Contract = crate::Host::Contract::Defaults()
			.iter()
			.any(|One| One.Id == Each.Contract)

			|| crate::Seal::Known(Store, Tabular::Table::Host_Contract, &Each.Contract);

		S!(Guard(
			Known_Contract,

			format!(
				"host override `{}` names unknown contract `{}`",

				Each.Id, Each.Contract
			)
		));

		let Known_Host = crate::Host::Defaults()
			.iter()
			.any(|One| One.Id == Each.Host)

			|| crate::Seal::Known(Store, Tabular::Table::Host, &Each.Host);

		S!(Guard(
			Known_Host,

			format!(
				"host override `{}` names unknown host `{}`",

				Each.Id, Each.Host
			)
		));

		let Known_Provider = crate::Host::Provider::Defaults()
			.iter()
			.any(|One| One.Id == Each.Provider)

			|| crate::Seal::Known(Store, Tabular::Table::Host_Provider, &Each.Provider);

		S!(Guard(
			Known_Provider,

			format!(
				"host override `{}` names unknown provider `{}`",

				Each.Id, Each.Provider
			)
		));

		Operational::Seal::Sealed(
			"host override",

			&Each.Id,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every host override names its id, contract, port, host, provider, precedence, guard and digest",
}

/// SHA-256 over the override's identity, target and guard.
pub fn Digest_For(Each:&Type) -> String {

	let Precedence = Each.Precedence.to_string();

	Operational::Seal::Digest(&[
		&Each.Id,

		&Each.Contract,

		&Each.Port,

		&Each.Host,

		&Each.Provider,

		&Precedence,

		&Each.Guard,
	])
}

/// Resolve one port with overrides first: the highest-precedence override for
/// `(Contract, Port)` wins when it names an active provider; otherwise the
/// active provider's binding is used. Returns `(provider id, expression)`.
pub fn Resolve(
	Contract:&str,

	Port:&str,

	Overrides:&[Type],

	Providers:&[crate::Host::Provider::Type],
) -> Result<(String, String), String> {

	let Matches:Vec<&Type> = Overrides
		.iter()
		.filter(|Each| Each.Contract == Contract && Each.Port == Port)
		.collect();

	if Matches.is_empty() {
		let Provider = crate::Host::Provider::Active(Contract, Providers)?;

		let Expr = crate::Host::Provider::Binding(Provider, Port)?;

		return Ok((Provider.Id.clone(), Expr));
	}

	let Top = Matches.iter().map(|Each| Each.Precedence).max().unwrap_or(0);

	let Winners:Vec<&Type> =
		Matches.iter().filter(|Each| Each.Precedence == Top).copied().collect();

	let One = ::Kernel::Identity::Unique(
		&Winners,

		|Each| Each.Id.as_str(),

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
		.find(|Each| Each.Id == One.Provider)
		.ok_or_else(|| {
			format!(
				"host override `{}` names absent provider `{}`",

				One.Id, One.Provider
			)
		})?;

	if Provider.State != "Active" {
		return Err(format!(
			"host override `{}` names provider `{}` which is {}",

			One.Id, Provider.Id, Provider.State
		));
	}

	let Expr = crate::Host::Provider::Binding(Provider, Port)?;

	Ok((Provider.Id.clone(), Expr))
}
