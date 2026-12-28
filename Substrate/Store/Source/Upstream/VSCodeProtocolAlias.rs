//! # LibraryStore::Upstream::VSCodeProtocolAlias: parsed `extHost.protocol.ts` channel aliases
//!
//! ## Contract
//!
//! - `VSCodeProtocolAlias` rows MUST record one parsed protocol alias pair:
//!   `Key` (the alias identifier) and `Value` (the canonical channel).
//! - The row key MUST be `Key`.
//! - A row without a key MUST be refused.
//!
//! ## Limits
//!
//! - Names only; the canonical channel is resolved through
//!   `VSCodeProtocolChannel`.

Family! {

	VSCodeProtocolAlias,

	Schema: "Land.Knowledge.VSCodeProtocolAlias/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProtocolAlias::Const,

	Title: "VSCodeProtocolAliases",

	Projection: "vscodeProtocolAliases",

	Key_Mode: Summary,

	Field {
		/// Alias identifier.
		Key: String,

		/// Canonical channel identifier.
		Value: String,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() {
			return Err(String::from("a protocol alias needs a key"));
		}

		Ok(())
	},

	Message: "every protocol alias names its alias key and canonical channel",
}

use std::path::Path;

use Tabular::Storage::Table;
