//! # LibraryStore::Contract::Proxy: the extension-host RPC proxies VSCode declares, in the store
//!
//! ## Contract
//!
//! - `Proxy` rows MUST record one `createProxyIdentifier` declaration: name,
//!   shape interface, module, line, file digest and side.
//! - A proxy without a name MUST be refused at derivation; a row that does not
//!   decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - Derived from source; the coverage check compares the proto against the
//!   source.
//! - No hand-written proxy list.

Family! {

	Proxy,

	Schema: "Land.Knowledge.Proxy/dev",

	Table: Tabular::Storage::Table::Contract::Command::Proxy::Const,

	Title: "Proxies",

	Projection: "proxies",

	Key_Mode: Summary,

	Field {
		/// The proxy name (`createProxyIdentifier('MainThreadX')`).
		ID: String,

		/// The shape interface named in the type argument, or empty when absent.
		Interface: String,

		Module: String,

		Line: Option<u32>,

		SourceSHA256: Option<String>,

		Side: String,

		Derivation: String,
	},

	Key: |Each: &Type| format!("{}@{}", Each.ID, Each.Module),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a proxy needs an id"));
		}

		Ok(())
	},

	Message: "every proxy names its id, interface, module, side and derivation",
}

/// Replace the proxy table with the records one derivation produced and
/// record the scan counters in the projection's metadata row.
pub fn Write_With(
	Store: &Path,

	Proxies: &[Type],

	Scanned: usize,

	Skipped: usize,

	Derivation: &str,

	Projection: &str,
) -> Result<usize, String> {
	crate::Foundation::Family::Write_With::Fn(
		Store, Proxies, SCHEMA, Scanned, Skipped, Derivation, Projection, Write,
	)
}

use std::path::Path;

use Tabular::Storage::Table;
