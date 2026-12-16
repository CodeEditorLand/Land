//! # Store::Event: one VSCode `onDid*` event, modelled as a fact
//!
//! ## What this is
//!
//! `Event` rows: `{ Service, Name, Signature, Module, Line }` - one row per
//! `onDid*` member in the pinned VSCode source, naming the service it belongs
//! to, the event name, its signature, the module (repo-relative path) and the
//! line.
//!
//! Declared through `Family!`; rows are ingested incrementally by the Rest/OXC
//! scanner (SPIKE-StateFamily) and gated by `Every_State_Event_Is_Modelled`.
//!
//! ## What it refuses
//!
//! - An event without a service, a name, a signature or a module.

crate::Family! {

	Event,

	Schema: "Land.Knowledge.Event/dev",

	Table: Event,

	Title: "Events",

	Projection: "events",

	Keys: Summary,

	Fields {
		Service: String,

		Name: String,

		Signature: String,

		Module: String,

		Line: u32,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Service, Each.Name),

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
