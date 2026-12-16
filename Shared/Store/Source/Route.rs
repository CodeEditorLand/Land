//! # Store::Route: who owns a command and what a composition needs to serve it
//!
//! ## What this is
//!
//! The `Route` table: authored rows mapping a derived command id to its
//! handler, the owner of the behaviour (Mountain, Sky, Cocoon, ...) and the
//! capability the composition must provide (e.g. `CommandRelay`) for the route
//! to be registered.
//!
//! Declared through `Family!` (with `Projection: "routes"`); validation reads
//! the `Capability` table, so a route naming a capability that does not exist
//! is refused at write and reported by `Route_Consistent`.
//!
//! ## Why it exists
//!
//! The command catalogue is derived (`Store::Command`); what an Element *does*
//! with a command is an authored decision. As records, registration and absence
//! become generated from data: a route whose capability is absent from a
//! composition is not registered (the caller sees "command not found"), never a
//! no-op claiming success.
//!
//! ## What it refuses
//!
//! - A route without a command, a handler or an owner: refused at write.
//! - A row that does not decode: reported with its key, never skipped.

use FactoryMacro::T;

Family! {

	Route,

	Schema: "Land.Knowledge.Route/dev",

	Table: Route,

	Title: "Routes",

	Projection: "routes",

	Fields {
		Command: String,

		Handler: String,

		Owner: String,

		Capability: String,

		State: String,
	},

	Key: |Each: &Type| Each.Command.clone(),

	Defaults: Defaults_Decl(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.Command.is_empty()

			|| Each.Handler.is_empty()

			|| Each.Owner.is_empty()

		{
			return Err(format!(
				"a route needs a command, a handler and an owner (got \
				 `{}` / `{}` / `{}`)",
				Each.Command, Each.Handler, Each.Owner
			));
		}

		if !Each.Capability.is_empty() {
			let Known = T!(crate::Capability::Read(Store) |> Default);

			if !Known.iter().any(|One| One.Id == Each.Capability) {
				return Err(format!(
					"route `{}` names capability `{}` that does not exist",

					Each.Command, Each.Capability
				));
			}
		}

		Ok(())
	},

	Message: "every route names a handler and owner, and an existing capability when set",
}

/// The authored routes for Mountain's command surface.
fn Defaults_Decl() -> Vec<Type> {

	let Rows:&[(&str, &str, &str, &str, &str)] = &[
		(
			"workbench.action.files.openFile",

			"OpenFile",

			"Mountain",

			"",

			"Routed",
		),

		(
			"workbench.action.files.save",

			"SaveDocument",

			"Mountain",

			"",

			"Routed",
		),

		(
			"editor.action.formatDocument",

			"FormatDocument",

			"Mountain",

			"",

			"Routed",
		),

		(
			"workbench.action.reloadWindow",

			"ReloadWindow",

			"Mountain",

			"",

			"Routed",
		),

		(
			"workbench.action.openWalkthrough",

			"OpenWalkthrough",

			"Mountain",

			"",

			"Stub",
		),

		("setContext", "SetContext", "Mountain", "", "Routed"),

		("vscode.open", "VSCodeOpen", "Mountain", "", "Routed"),

		("vscode.openFolder", "VSCodeOpen", "Mountain", "", "Routed"),

		(
			"workbench.action.closeActiveEditor",

			"CloseDocument",

			"Sky",

			"CommandRelay",

			"Routed",
		),
	];

	Rows.iter()
		.map(|(Command, Handler, Owner, Capability, State)| {
			Type {
				Command:Command.to_string(),

				Handler:Handler.to_string(),

				Owner:Owner.to_string(),

				Capability:Capability.to_string(),

				State:State.to_string(),
			}
		})
		.collect()
}
