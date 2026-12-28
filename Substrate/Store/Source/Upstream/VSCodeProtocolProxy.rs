//! # LibraryStore::Upstream::VSCodeProtocolProxy: declared protocol proxy identifiers
//!
//! ## Contract
//!
//! - `VSCodeProtocolProxy` rows MUST record one declared
//!   `createProxyIdentifier` row: `ID`, `Interface`, `Module`, `Line`,
//!   `SourceSHA256`, `Side` and `Derivation`.
//! - The row key MUST be `ID`.
//! - A row without an id MUST be refused.
//!
//! ## Limits
//!
//! - Declared identifiers only; channel wiring lives in
//!   `VSCodeProtocolChannel`.

Family! {

	VSCodeProtocolProxy,

	Schema: "Land.Knowledge.VSCodeProtocolProxy/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProtocolProxy::Const,

	Title: "VSCodeProtocolProxies",

	Projection: "vscodeProtocolProxies",

	Key_Mode: Summary,

	Field {
		/// Proxy identifier (`MainThreadAuthentication`).
		ID: String,

		/// Shape interface named in the type argument.
		#[serde(default)]
		Interface: String,

		#[serde(default)]
		Module: String,

		#[serde(default)]
		Line: Option<u32>,

		#[serde(default)]
		SourceSHA256: Option<String>,

		#[serde(default)]
		Side: String,

		#[serde(default)]
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a protocol proxy needs an id"));
		}

		Ok(())
	},

	Message: "every protocol proxy names its id, interface and derivation",
}

use std::path::Path;

use Tabular::Storage::Table;
