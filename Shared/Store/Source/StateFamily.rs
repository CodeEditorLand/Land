//! # Store::StateFamily: one VSCode state enum, modelled as a family
//!
//! ## What this is
//!
//! `StateFamily` rows: `{ Name, Module, Line, Members }` - one row per
//! `export const enum ...State|Phase|Kind|Reason|Mode` in the pinned VSCode
//! source, with the module (repo-relative path), the declaration line and the
//! member names.
//!
//! Declared through `Family!`; rows are ingested incrementally by the Rest/OXC
//! scanner (SPIKE-StateFamily) and gated by `Every_State_Enum_Is_Modelled`.
//!
//! ## What it refuses
//!
//! - A state family without a name or a module.
//! - A state family with no members.

use FactoryMacro::T;

Family! {

	StateFamily,

	Schema: "Land.Knowledge.StateFamily/dev",

	Table: StateFamily,

	Title: "StateFamilies",

	Projection: "statefamilies",

	Keys: Summary,

	Fields {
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
pub fn From_Machines(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let Machines = T!(crate::Machine::Read(Store) |> Default);

	let mut Out = Vec::new();

	for Name in [
		"Lifecycle",

		"Workspace",

		"Window",

		"Configuration",

		"Storage",

		"ExtensionHost",
	] {
		let mut States:Vec<String> = Vec::new();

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
			Name:String::from(Name),

			Module:String::from("Machine::Defaults"),

			Line:0,

			Members:States,
		});
	}

	Ok(Out)
}
