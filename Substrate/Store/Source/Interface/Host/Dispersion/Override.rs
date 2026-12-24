//! # LibraryStore::Host_Override: a per-port overload of a host provider binding
//!
//! ## Contract
//!
//! - `Host_Override` rows `{ ID, Contract, Port, Host, Provider, Precedence,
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

	Table: Tabular::Storage::Table::Host::Adapter::Host_Override::Const,

	Title: "HostOverrides",

	Projection: "host_overrides",

	Key_Mode: Summary,

	Field {
		/// Stable override id (`Tauri/Clipboard/macOS`).
		ID: String,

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

		/// SHA-256 over `ID|Contract|Port|Host|Provider|Precedence|Guard`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a host override",

			&[
				("Id", &Each.ID),

				("Contract", &Each.Contract),

				("Port", &Each.Port),

				("Host", &Each.Host),

				("Provider", &Each.Provider),
			],
		)?;

		if Each.Precedence == 0 {
			return Err(format!(
				"host override `{}` needs a precedence above zero",

				Each.ID
			));
		}

		S!(Guard(
			crate::Interface::Host::Declaration::Contract::Ports::Const.contains(&Each.Port.as_str()),

			format!(
				"host override `{}` names unknown port `{}`",

				Each.ID, Each.Port
			)
		));

		let Known_Contract = crate::Interface::Host::Declaration::Contract::Defaults()
			.iter()
			.any(|One| One.ID == Each.Contract)

			|| crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Host::Adapter::Host_Contract::Const, &Each.Contract);

		S!(Guard(
			Known_Contract,

			format!(
				"host override `{}` names unknown contract `{}`",

				Each.ID, Each.Contract
			)
		));

		let Known_Host = crate::Interface::Host::Defaults()
			.iter()
			.any(|One| One.ID == Each.Host)

			|| crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Host::Adapter::Host::Const, &Each.Host);

		S!(Guard(
			Known_Host,

			format!(
				"host override `{}` names unknown host `{}`",

				Each.ID, Each.Host
			)
		));

		let Known_Provider = crate::Interface::Host::Dispersion::Provider::Defaults()
			.iter()
			.any(|One| One.ID == Each.Provider)

			|| crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Host::Adapter::Host_Provider::Const, &Each.Provider);

		S!(Guard(
			Known_Provider,

			format!(
				"host override `{}` names unknown provider `{}`",

				Each.ID, Each.Provider
			)
		));

		Operational::Seal::Sealed::Fn(
			"host override",

			&Each.ID,

			&Each.Digest,

			&Digest_For::Fn(Each),
		)?;

		Ok(())
	},

	Message: "every host override names its id, contract, port, host, provider, precedence, guard and digest",
}

#[path = "Override/Digest_For.rs"]
pub mod Digest_For;

#[path = "Override/Resolve.rs"]
pub mod Resolve;

