//! # LibraryStore::Contract::Route: who owns a command and what a composition needs to serve it
//!
//! ## Contract
//!
//! - `Route` rows MUST map a derived command id to handler, owner and the
//!   capability the composition must provide; rows MUST be declared through
//!   `Family!` (`Projection: "routes"`).
//! - Validation MUST read `Capability`, refusing an unknown capability at write
//!   and reporting by `Route_Consistent`; a route without command, handler or
//!   owner MUST be refused; a row that does not decode MUST be reported with
//!   its key.
//!
//! ## Limits
//!
//! - The command catalogue is derived; what an Element does with a command is
//!   authored.
//! - A route whose capability is absent from a composition MUST NOT register,
//!   never a no-op claiming success.

Family! {

	Route,

	Schema: "Land.Knowledge.Route/dev",

	Table: Tabular::Storage::Table::Structure::Record::Route::Const,

	Title: "Routes",

	Projection: "routes",

	Field {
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
			let Known = S!(crate::Contract::Capability::Read(Store) |> Default);

			S!(Guard(
				Known.iter().any(|One| One.ID == Each.Capability),

				format!(
					"route `{}` names capability `{}` that does not exist",

					Each.Command, Each.Capability
				)
			));
		}

		Ok(())
	},

	Message: "every route names a handler and owner, and an existing capability when set",
}

/// The authored routes for Mountain's command surface.
fn Defaults_Decl() -> Vec<Type> {

	let Row:&[(&str, &str, &str, &str, &str)] = &[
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

			"Sky",

			"CommandRelay",

			"Routed",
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

	S!(Mapped(Row, |(Command, Handler, Owner, Capability, State)| {
		Type {
			Command:Command.to_string(),

			Handler:Handler.to_string(),

			Owner:Owner.to_string(),

			Capability:Capability.to_string(),

			State:State.to_string(),
		}
	}))
}
