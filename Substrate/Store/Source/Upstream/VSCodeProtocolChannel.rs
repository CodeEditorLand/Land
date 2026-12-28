//! # LibraryStore::Upstream::VSCodeProtocolChannel: parsed `extHost.protocol.ts` channels
//!
//! ## Contract
//!
//! - `VSCodeProtocolChannel` rows MUST record one parsed protocol channel:
//!   `Name`, `ContextKey`, `Shape` and the `Methods` names in source order.
//! - The row key MUST be `Name`.
//! - A row without a name MUST be refused.
//!
//! ## Limits
//!
//! - Method signatures live in `VSCodeProtocolMethod` rows owned by the shape;
//!   channel methods are the same rows (a channel never owns a separate
//!   signature).

Family! {

	VSCodeProtocolChannel,

	Schema: "Land.Knowledge.VSCodeProtocolChannel/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProtocolChannel::Const,

	Title: "VSCodeProtocolChannels",

	Projection: "vscodeProtocolChannels",

	Key_Mode: Summary,

	Field {
		/// Canonical channel identifier (`MainThreadAuthentication`).
		Name: String,

		/// Context key used to obtain the proxy.
		#[serde(default)]
		ContextKey: String,

		/// Shape interface name backing the channel.
		#[serde(default)]
		Shape: String,

		/// `$` method names of the channel, in source order.
		#[serde(default)]
		Methods: Vec<String>,
	},

	Key: |Each: &Type| Each.Name.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty() {
			return Err(String::from("a protocol channel needs a name"));
		}

		Ok(())
	},

	Message: "every protocol channel names its shape and method names",
}

use std::path::Path;

use Tabular::Storage::Table;
