//! # LibraryStore::Lifecycle::StateFamily: one VSCode state enum, modelled as a family
//!
//! ## Contract
//!
//! - `StateFamily` rows `{ Name, Module, Line, Members }` MUST record one
//!   `export const enum ...State|Phase|Kind|Reason|Mode` in pinned VSCode
//!   source.
//! - Rows MUST be declared through `Family!`; the Rest/OXC scanner ingests
//!   incrementally and `Every_State_Enum_Is_Modelled` gates them.
//! - A state family without name/module or with no members MUST be refused.
//!
//! ## Limits
//!
//! - Derived facts only; no hand-written enum list.
//! - Declaration only; the scanner owns ingestion.

Family! {

	StateFamily,

	Schema: "Land.Knowledge.StateFamily/dev",

	Table: Tabular::Storage::Table::Model::State::StateFamily::Const,

	Title: "StateFamilies",

	Projection: "statefamilies",

	Key_Mode: Summary,

	Field {
		Name: String,

		Module: String,

		Line: u32,

		Members: Vec<String>,
	},

	Key: |Each: &Type| format!("{}:{}#{}", Each.Module, Each.Line, Each.Name),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty() || Each.Module.is_empty() {
			return Err(String::from(
				"a state family needs a name and a module",
			));
		}

		if Each.Members.is_empty() {
			return Err(format!(
				"state family `{}` has no members",

				Each.Name
			));
		}

		Ok(())
	},

	Message: "every state family has a name, a module and at least one member",
}

/// Derive state families from the authored protocol machines: one row per
/// lifecycle machine (`Lifecycle`, `Workspace`, `Window`, `Configuration`,
/// `Storage`, `ExtensionHost`), its `Members` the sorted distinct states of
/// its transitions.
pub fn From_Machines(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Machines = S!(crate::Lifecycle::Machine::Read(Store) |> Default);

	let mut Out = Vec::new();

	for Name in [
		"Lifecycle",
		"Workspace",
		"Window",
		"Configuration",
		"Storage",
		"ExtensionHost",
	] {
		let mut States: Vec<String> = Vec::new();

		for Each in Machines.iter().filter(|Each| Each.Machine == Name) {
			for State in [&Each.From, &Each.To] {
				if !States.contains(State) {
					States.push(State.clone());
				}
			}
		}

		if States.is_empty() {
			continue;
		}

		States.sort();

		Out.push(Type {
			Line: 0,

			Members: States,

			Module: String::from("Machine::Defaults"),

			Name: String::from(Name),
		});
	}

	Ok(Out)
}
