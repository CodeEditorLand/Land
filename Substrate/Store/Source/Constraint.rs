//! # LibraryStore::Constraint: the constraints a composition must satisfy
//!
//! ## Contract
//!
//! - `Constraint` rows `{ ID, Host, Required, Forbidden }` MUST record the
//!   destination host and required/forbidden capability ids; `Defaults` holds
//!   the active desktop row; `From` maps a resolved build request to the row.
//! - A constraint without id or host, or a capability in both `Required` and
//!   `Forbidden`, MUST be refused at write; `From` MUST refuse a profile with
//!   no features, the `Electron` workbench, or any other unknown workbench by
//!   name.
//!
//! ## Limits
//!
//! - `Selection::Derive` solves against declared ground; changing requirements
//!   is a record change.
//! - Rows are declared through `Family!` (`Projection: "constraint"`).

Family! {

	Constraint,

	Schema: "Land.Knowledge.Constraint/dev",

	Table: Constraint,

	Title: "Constraint",

	Projection: "constraint",

	Field {
		ID: String,

		Host: String,

		Required: Vec<String>,

		Forbidden: Vec<String>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Host.is_empty() {
			return Err(String::from(
				"a constraint record needs an id and a host",
			));
		}

		for ID in &Each.Required {
			if Each.Forbidden.iter().any(|Each| Each == ID) {
				return Err(format!(
					"constraint `{}` requires and forbids `{ID}`",

					Each.ID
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
		ID:String::from("Active"),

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
			Forbidden:Vec::new(),

			Host:String::from("Desktop"),

			ID:String::from("Active"),

			Required:vec![
				String::from("CommandRelay"),

				String::from("Window"),

				String::from("DocumentService"),
			],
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

			let Tauri_IPC = Feature("tauri_ipc");

			let Mountain_Providers = Feature("mountain_providers");

			if !Tauri_IPC && !Mountain_Providers {
				Ok(Type {
					Forbidden:vec![String::from("Window")],

					Host:String::from("Server"),

					ID:String::from("Active"),

					Required:vec![String::from("DocumentService")],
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
