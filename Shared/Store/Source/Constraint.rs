//! # Store::Constraint: the constraints a composition must satisfy
//!
//! ## What this is
//!
//! `Constraint` rows: `{ Id, Host, Required, Forbidden }` - the declared
//! constraints a build asks of its composition. `Host` names the destination,
//! `Required` names the capability ids the composition must provide and
//! `Forbidden` names the ids it must not provide.
//!
//! Declared through `Family!` (with `Projection: "constraint"` so the write
//! also records `Metadata/constraint`). `Defaults` holds the one `Active` row
//! for the desktop build. `From` maps a resolved build request (profile
//! workbench and feature flags) to the `Constraint` row it asks for.
//!
//! ## Why it exists
//!
//! `Selection::Derive` needs declared ground to solve against. Without a
//! constraint record, the active selection is an authored answer that can drift
//! from the composition and capability tables. As a row, the constraints are
//! visible to the reducer, the checks and the projections, and changing what a
//! build requires is a record change rather than an environment override.
//! `From` keeps that mapping a pure function of the request: the workbench
//! names the host and the features decide whether a browser build still needs
//! the desktop shell, so the `web-browser` profile becomes a real constraint
//! set instead of an environment override.
//!
//! ## What it refuses
//!
//! - A constraint record without an id or a host: refused at write.
//! - A capability id present in both `Required` and `Forbidden`: refused at
//!   write, because no composition can both provide and omit it.
//! - `From` on a profile with no features: refused, because a bundler profile
//!   has no host.
//! - `From` on the `Electron` workbench: refused by name, its host has no
//!   destination yet.
//! - `From` on any other workbench: refused, naming the workbench.

Family! {

	Constraint,

	Schema: "Land.Knowledge.Constraint/dev",

	Table: Constraint,

	Title: "Constraint",

	Projection: "constraint",

	Fields {
		Id: String,

		Host: String,

		Required: Vec<String>,

		Forbidden: Vec<String>,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Host.is_empty() {
			return Err(String::from(
				"a constraint record needs an id and a host",
			));
		}

		for Id in &Each.Required {
			if Each.Forbidden.iter().any(|Each| Each == Id) {
				return Err(format!(
					"constraint `{}` requires and forbids `{Id}`",

					Each.Id
				));
			}
		}

		Ok(())
	},

	Message: "every constraint record has an id and host; no id is both required and forbidden",
}

/// The authored default constraints for the active desktop build.
fn Defaults_Decl() -> Vec<Type> {
	vec![Type {
		Id:String::from("Active"),

		Host:String::from("Desktop"),

		Required:vec![
			String::from("CommandRelay"),
			String::from("Window"),
			String::from("DocumentService"),
		],

		Forbidden:Vec::new(),
	}]
}

/// Map a resolved build request to the constraints it asks for: the workbench
/// names the host, the feature flags decide whether a browser build still
/// needs the desktop shell. A profile with no features has no host; `Electron`
/// has no destination yet; any other workbench is refused by name.
pub fn From(
	Workbench:&str,

	Features:&[(String, bool)],
) -> Result<Type, String> {
	if Features.is_empty() {
		return Err(String::from(
			"profile declares no features: a bundler profile has no host",
		));
	}

	let Desktop = || {
		Type {
			Id:String::from("Active"),

			Host:String::from("Desktop"),

			Required:vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],

			Forbidden:Vec::new(),
		}
	};

	match Workbench {
		"Mountain" => Ok(Desktop()),

		"Browser" => {
			let Feature = |Name:&str| {
				Features
					.iter()
					.find(|Each| Each.0 == Name)
					.map(|Each| Each.1)
					.unwrap_or(false)
			};

			let Tauri_Ipc = Feature("tauri_ipc");

			let Mountain_Providers = Feature("mountain_providers");

			if !Tauri_Ipc && !Mountain_Providers {
				Ok(Type {
					Id:String::from("Active"),

					Host:String::from("Server"),

					Required:vec![String::from("DocumentService")],

					Forbidden:vec![String::from("Window")],
				})
			} else {
				Ok(Desktop())
			}
		},

		"Electron" => Err(String::from("Electron host has no destination yet")),

		Other => {
			Err(format!(
				"unknown workbench `{Other}`: no constraint record declared"
			))
		},
	}
}
