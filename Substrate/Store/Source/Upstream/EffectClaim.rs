//! # LibraryStore::Upstream::EffectClaim: Mountain's Track/Effect claims reflected as rows
//!
//! ## Contract
//!
//! - `EffectClaim` rows MUST record one claimed method: `Domain`, `Method`,
//!   `Kind` (`Exact`, `Prefix`, `Suffix` or `Gate`) and `Known` (whether an
//!   `Exact` method resolves to a wire in `Common::IPC::Channel`).
//! - The row key MUST be `Domain@Method@Kind`.
//! - A row without a domain, method or kind MUST be refused.

Family! {

	EffectClaim,

	Schema: "Land.Knowledge.EffectClaim/dev",

	Table: Tabular::Storage::Table::Upstream::EffectClaim::Const,

	Title: "EffectClaims",

	Projection: "effectClaims",

	Key_Mode: Summary,

	Field {
		/// The domain name: leaf directory name or legacy module stem.
		Domain: String,

		/// The method or prefix the domain claims.
		Method: String,

		/// `Exact`, `Prefix`, `Suffix` or `Gate`.
		Kind: String,

		/// Whether an `Exact` method resolves to a wire in `Common::IPC::Channel`.
		Known: bool,
	},

	Key: |Each: &Type| format!(
		"{}@{}@{}",

		Each.Domain, Each.Method, Each.Kind
	),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Domain.is_empty()

			|| Each.Method.is_empty()

			|| Each.Kind.is_empty()

		{
			return Err(String::from(
				"an effect claim needs a domain, method and kind",
			));
		}

		Ok(())
	},

	Message: "every effect claim names its domain, method and kind",
}

use std::path::Path;

use Tabular::Storage::Table;
