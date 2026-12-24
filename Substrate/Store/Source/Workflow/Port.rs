//! # LibraryStore::Workflow::Port: the lifecycle port of an operating procedure
//!
//! ## Contract
//!
//! - `Port` rows `{ ID, Hooks, Contract, Lifecycle }` MUST record a stable set
//!   of hook names and the state machine attached to it.
//! - A port without id, hooks, contract or machine MUST be refused at write.
//!
//! ## Limits
//!
//! - Hooks are events; transitions name the port's hooks; the port never
//!   changes when the machine is improved.
//! - `Port::Lifecycle` derives the procedure machine from the hooks; no
//!   hand-written machine.

Family! {

	Port,

	Schema: "Land.Knowledge.Port/dev",

	Table: Tabular::Storage::Table::Contract::Fact::Port::Const,

	Title: "Ports",

	Projection: "ports",

	Field {
		ID: String,

		Hooks: Vec<String>,

		Contract: String,

		Lifecycle: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Hooks.is_empty()

			|| Each.Contract.is_empty()

			|| Each.Lifecycle.is_empty()

		{
			return Err(String::from(
				"a port needs an id, hooks, contract and lifecycle",
			));
		}

		let mut Seen:bbtree::unsync::BBTreeSet<&str> =
			bbtree::unsync::BBTreeSet::new();

		for Hook in &Each.Hooks {
			if Hook.is_empty() {
				return Err(format!("port `{}` has an empty hook", Each.ID));
			}

			S!(Guard(
				Seen.insert(Hook.as_str()),

				format!(
					"port `{}` repeats hook `{Hook}`",

					Each.ID
				)
			));
		}

		Ok(())
	},

	Message: "every port names its id, hooks, contract and the lifecycle attached to it",
}

#[path = "Port/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Port/Cap.rs"]
pub mod Cap;

#[path = "Port/Lifecycle.rs"]
pub mod Lifecycle;

