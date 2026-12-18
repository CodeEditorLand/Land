//! # Store::Port: the lifecycle port of an operating procedure
//!
//! ## Contract
//!
//! - `Port` rows `{ Id, Hooks, Contract, Lifecycle }` MUST record a stable set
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

	Table: Port,

	Title: "Ports",

	Projection: "ports",

	Field {
		Id: String,

		Hooks: Vec<String>,

		Contract: String,

		Lifecycle: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

			|| Each.Hooks.is_empty()

			|| Each.Contract.is_empty()

			|| Each.Lifecycle.is_empty()

		{
			return Err(String::from(
				"a port needs an id, hooks, contract and lifecycle",
			));
		}

		let mut Seen:std::collections::BTreeSet<&str> =
			std::collections::BTreeSet::new();

		for Hook in &Each.Hooks {
			if Hook.is_empty() {
				return Err(format!("port `{}` has an empty hook", Each.Id));
			}

			S!(Guard(
				Seen.insert(Hook.as_str()),

				format!(
					"port `{}` repeats hook `{Hook}`",

					Each.Id
				)
			));
		}

		Ok(())
	},

	Message: "every port names its id, hooks, contract and the lifecycle attached to it",
}

/// The lifecycle ports of the assembly, export and inference operating
/// procedures.
fn Defaults_Decl() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("Procedure/Assembly"),

			Hooks:vec![
				String::from("begin"),
				String::from("derive"),
				String::from("gate"),
				String::from("measure"),
				String::from("apply"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract:String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle:String::from("Procedure/Assembly"),
		},
		Type {
			Id:String::from("Procedure/Export"),

			Hooks:vec![
				String::from("resolve"),
				String::from("derive"),
				String::from("compile"),
				String::from("stage"),
				String::from("build"),
				String::from("package"),
				String::from("verify"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract:String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle:String::from("Procedure/Export"),
		},
		Type {
			Id:String::from("Procedure/Infer"),

			Hooks:vec![
				String::from("scan"),
				String::from("parse"),
				String::from("extract"),
				String::from("lower"),
				String::from("project"),
				String::from("verify"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract:String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle:String::from("Procedure/Infer"),
		},
		Type {
			Id:String::from("Procedure/Substitute"),

			Hooks:vec![
				String::from("resolve"),
				String::from("contract"),
				String::from("lower"),
				String::from("wire"),
				String::from("verify"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract:String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle:String::from("Procedure/Substitute"),
		},
	]
}

fn Cap(S:&str) -> String {
	let mut Chars = S.chars();

	match Chars.next() {
		Some(First) => {
			First.to_uppercase().collect::<String>() + Chars.as_str()
		},

		None => String::new(),
	}
}

/// Derive the procedure's state machine from the port's hooks: `Idle` enters
/// the first hook's state, the hooks chain in order, the last loops back to the
/// first (`settle` then `begin`), and every state retires to `Retired`.
pub fn Lifecycle(Port:&Type) -> Vec<crate::Machine::Type> {
	let mut Out:Vec<crate::Machine::Type> = Vec::new();

	let Hooks:Vec<String> = Port
		.Hooks
		.iter()
		.filter(|Each| Each.as_str() != "retire")
		.cloned()
		.collect();

	if Hooks.is_empty() {
		return Out;
	}

	let First = Cap(&Hooks[0]);

	Out.push(crate::Machine::Type {
		Machine:Port.Lifecycle.clone(),

		From:String::from("Idle"),

		Event:Hooks[0].clone(),

		To:First.clone(),

		Guard:format!("hook:{}", Hooks[0]),
	});

	for I in 0..Hooks.len() {
		let From = Cap(&Hooks[I]);

		let (Event, To) = if I + 1 < Hooks.len() {
			(Hooks[I + 1].clone(), Cap(&Hooks[I + 1]))
		} else {
			(Hooks[0].clone(), First.clone())
		};

		Out.push(crate::Machine::Type {
			Machine:Port.Lifecycle.clone(),

			From,

			Event:Event.clone(),

			To,

			Guard:format!("hook:{Event}"),
		});
	}

	if Port.Hooks.iter().any(|Each| Each == "retire") {
		let mut Sources:Vec<String> = vec![String::from("Idle")];

		for Hook in &Hooks {
			Sources.push(Cap(Hook));
		}

		for Source in Sources {
			Out.push(crate::Machine::Type {
				Machine:Port.Lifecycle.clone(),

				From:Source,

				Event:String::from("retire"),

				To:String::from("Retired"),

				Guard:String::from("hook:retire"),
			});
		}
	}

	Out
}
