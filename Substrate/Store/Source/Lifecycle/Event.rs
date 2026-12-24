//! # LibraryStore::Lifecycle::Event: one VSCode `onDid*` event, modelled as a fact
//!
//! ## Contract
//!
//! - `Event` rows `{ Service, Name, Signature, Module, Line }` MUST record one
//!   `onDid*` member in the pinned VSCode source.
//! - Rows MUST be declared through `Family!`; the Rest/OXC scanner ingests
//!   incrementally and `Every_State_Event_Is_Modelled` gates them.
//! - The row key MUST be `Service@Name@Module@Line`, so the same `Service@Name`
//!   declared in two modules (e.g. an interface re-declared in a `.d.ts`) or at
//!   two lines does not collapse into one row.
//! - An event without a service, name, signature or module MUST be refused.
//!
//! ## Limits
//!
//! - Derived facts only; no hand-written event list.
//! - Declaration only; the scanner owns ingestion.

Family! {

	Event,

	Schema: "Land.Knowledge.Event/dev",

	Table: Tabular::Storage::Table::Model::State::Event::Const,

	Title: "Events",

	Projection: "events",

	Key_Mode: Summary,

	Field {
		Service: String,

		Name: String,

		Signature: String,

		Module: String,

		Line: u32,
	},

	Key: |Each: &Type| format!(
		"{}@{}@{}@{}",

		Each.Service, Each.Name, Each.Module, Each.Line
	),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Service.is_empty()

			|| Each.Name.is_empty()

			|| Each.Signature.is_empty()

			|| Each.Module.is_empty()

		{
			return Err(String::from(
				"an event needs a service, a name, a signature and a module",
			));
		}

		Ok(())
	},

	Message: "every state event names a service, an event, a signature and a module",
}
