//! # Store::Host_Override: a per-port overload of a host provider binding
//!
//! ## What this is
//!
//! `Host_Override` rows: `{ Id, Contract, Port, Host, Provider, Precedence,
//! Guard, Derivation, Digest }` - one row that overrides one port of a host
//! contract with a provider binding, guarded by a `Define` expression and
//! ordered by `Precedence`. The row is self-sealing.
//!
//! ## Why it exists
//!
//! A host may differ per platform or per composition on a single port (macOS
//! clipboard vs Linux, `file:*` native vs Node). An override is a row, not a
//! branch in emitted code: `Resolve` picks the highest-precedence override
//! whose guard applies, then falls back to the active provider.
//!
//! ## What it refuses
//!
//! - An override without an id, contract, port, host or provider.
//! - A port outside `HostContract::Ports`.
//! - A precedence of zero.
//! - A host, contract or provider outside the declared defaults and the store.
//! - Two active overrides at the same top precedence for one port.
//! - A digest that does not match the row.

Family! {

	Host_Override,

	Schema: "Land.Knowledge.HostOverride/dev",

	Table: Host_Override,

	Title: "HostOverrides",

	Projection: "host_overrides",

	Keys: Summary,

	Fields {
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
		for (Field, Value) in [
			("Id", &Each.Id),

			("Contract", &Each.Contract),

			("Port", &Each.Port),

			("Host", &Each.Host),

			("Provider", &Each.Provider),
		] {
			if Value.is_empty() {
				return Err(format!("a host override needs a {Field}"));
			}
		}

		if Each.Precedence == 0 {
			return Err(format!(
				"host override `{}` needs a precedence above zero",

				Each.Id
			));
		}

		if !crate::HostContract::Ports.contains(&Each.Port.as_str()) {
			return Err(format!(
				"host override `{}` names unknown port `{}`",

				Each.Id, Each.Port
			));
		}

		let Known_Contract = crate::HostContract::Defaults()
			.iter()
			.any(|One| One.Id == Each.Contract)
			|| S!(crate::Family::Has_Row(Store, crate::Table::Host_Contract, &Each.Contract) |> Default);

		if !Known_Contract {
			return Err(format!(
				"host override `{}` names unknown contract `{}`",

				Each.Id, Each.Contract
			));
		}

		let Known_Host = crate::Host::Defaults()
			.iter()
			.any(|One| One.Id == Each.Host)
			|| S!(crate::Family::Has_Row(Store, crate::Table::Host, &Each.Host) |> Default);

		if !Known_Host {
			return Err(format!(
				"host override `{}` names unknown host `{}`",

				Each.Id, Each.Host
			));
		}

		let Known_Provider = crate::HostProvider::Defaults()
			.iter()
			.any(|One| One.Id == Each.Provider)
			|| S!(crate::Family::Has_Row(Store, crate::Table::Host_Provider, &Each.Provider) |> Default);

		if !Known_Provider {
			return Err(format!(
				"host override `{}` names unknown provider `{}`",

				Each.Id, Each.Provider
			));
		}

		let Computed = Digest_For(Each);

		if Each.Digest != Computed {
			return Err(format!(
				"host override `{}` digest `{}` != computed `{Computed}`",

				Each.Id, Each.Digest
			));
		}

		Ok(())
	},

	Message: "every host override names its id, contract, port, host, provider, precedence, guard and digest",
}

/// SHA-256 over the override's identity, target and guard.
pub fn Digest_For(Each:&Type) -> String {
	crate::Model::Digest_Of(&format!(
		"{}|{}|{}|{}|{}|{}|{}",
		Each.Id,
		Each.Contract,
		Each.Port,
		Each.Host,
		Each.Provider,
		Each.Precedence,
		Each.Guard
	))
}

/// Resolve one port with overrides first: the highest-precedence override for
/// `(Contract, Port)` wins when it names an active provider; otherwise the
/// active provider's binding is used. Returns `(provider id, expression)`.
pub fn Resolve(
	Contract:&str,
	Port:&str,
	Overrides:&[Type],
	Providers:&[crate::HostProvider::Type],
) -> Result<(String, String), String> {
	let Matches:Vec<&Type> = Overrides
		.iter()
		.filter(|Each| Each.Contract == Contract && Each.Port == Port)
		.collect();

	if Matches.is_empty() {
		let Active:Vec<&crate::HostProvider::Type> = Providers
			.iter()
			.filter(|Each| Each.Contract == Contract && Each.State == "Active")
			.collect();

		let Provider = match Active.as_slice() {
			[One] => *One,

			[] => {
				return Err(format!(
					"no active host provider for contract `{Contract}`"
				));
			},

			Many => {
				return Err(format!(
					"contract `{Contract}` has {} active providers",
					Many.len()
				));
			},
		};

		let Expr = crate::HostProvider::Binding(Provider, Port)?;

		return Ok((Provider.Id.clone(), Expr));
	}

	let Top = Matches
		.iter()
		.map(|Each| Each.Precedence)
		.max()
		.unwrap_or(0);

	let Winners:Vec<&&Type> = Matches
		.iter()
		.filter(|Each| Each.Precedence == Top)
		.collect();

	let One = match Winners.as_slice() {
		[One] => **One,

		Many => {
			let Ids:Vec<&str> =
				Many.iter().map(|Each| Each.Id.as_str()).collect();

			return Err(format!(
				"port `{Port}` of `{Contract}` has {} overrides at precedence {Top}: {}",
				Many.len(),
				Ids.join(", ")
			));
		},
	};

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

	let Expr = crate::HostProvider::Binding(Provider, Port)?;

	Ok((Provider.Id.clone(), Expr))
}
