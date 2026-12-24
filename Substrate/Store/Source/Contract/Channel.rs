//! # LibraryStore::Contract::Channel: the IPC channels VSCode registers, in the store
//!
//! ## Contract
//!
//! - `Channel` rows MUST record one registered channel: id, handler expression,
//!   named service, module, line, file digest and side.
//! - The row key MUST be `ID@Module@Line`: one module may register the same id
//!   at two sites, and each registration site is its own row.
//! - A channel without an id MUST be refused at derivation, never stored blank.
//!
//! ## Limits
//!
//! - Derived from source; the registration mechanism is producer knowledge
//!   passed in with the write.
//! - Replaces the hand-written bridge list; rows and projection metadata are
//!   replaced in one transaction; a row that does not decode is reported with
//!   its key, never skipped.

use std::path::Path;

use Tabular::Storage::Table;

Family! {

	Channel,

	Schema: "Land.Knowledge.Channel/dev",

	Table: Tabular::Storage::Table::Contract::Service::Channel::Const,

	Title: "Channels",

	Projection: "channels",

	Key_Mode: Summary,

	Field {
		/// The channel id (`registerChannel('id', ...)`).
		ID: String,

		/// The handler expression, as source text (trimmed) - the evidence for the
		/// id.
		Target: String,

		/// The service the handler is built from, or empty when the handler names
		/// none.
		Service: String,

		/// The tree-relative module that registers it.
		Module: String,

		/// The line of the registration, as evidence; `None` when unknown.
		Line: Option<u32>,

		/// The SHA-256 of the declaring file, as evidence; `None` when unknown.
		SourceSha256: Option<String>,

		/// Where it runs: `node`, `browser`, `both`, or `unknown`.
		Side: String,

		/// What produced this record.
		Derivation: String,
	},

	Key: |Each: &Type| format!(
		"{}@{}@{}",

		Each.ID,

		Each.Module,

		Each.Line.unwrap_or(0)
	),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a channel needs an id"));
		}

		Ok(())
	},

	Message: "every channel names its id, target, service, module, side and derivation",
}

#[path = "Channel/Write_With.rs"]
pub mod Write_With;

#[path = "Channel/Reach.rs"]
pub mod Reach;

