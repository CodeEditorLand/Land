//! # LibraryStore::Error: tailored, boundary-specific error contracts
//!
//! ## Contract
//!
//! - `Error` rows `{ ID, Boundary, Kind, Code, When, Recovery, Gate }` MUST
//!   model one runtime error a boundary can raise; rows MUST be declared
//!   through `Family!`.
//! - An error without boundary, kind or code MUST be refused.
//!
//! ## Limits
//!
//! - Probes emit typed niche errors, not generic panics.
//! - Declaration only; `Error_Consistent` gates it.

Family! {

	Error,

	Schema: "Land.Knowledge.Error/dev",

	Table: Error,

	Title: "Errors",

	Projection: "errors",

	Field {
		ID: String,

		Boundary: String,

		Kind: String,

		Code: String,

		When: String,

		Recovery: String,

		Gate: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Boundary.is_empty()

			|| Each.Kind.is_empty()

			|| Each.Code.is_empty()

		{
			return Err(String::from(
				"an error needs an id, boundary, kind and code",
			));
		}

		let Rest = [&Each.When, &Each.Recovery, &Each.Gate];

		if Rest.iter().any(|Each| Each.is_empty()) {
			return Err(String::from("error contract is missing a field"));
		}

		Ok(())
	},

	Message: "every error contract has id, boundary, kind, code, when, recovery and gate",
}

fn Defaults_Decl() -> Vec<Type> {

	vec![
		Row(
			"Document.SaveError",

			"Document",

			"Error",

			"E_DOC_SAVE",

			"Dirty--SaveError-->Dirty",

			"retry-or-notify",
		),

		Row(
			"Document.DirtyOnClose",

			"Document",

			"Refusal",

			"E_DOC_DIRTY_CLOSE",

			"Dirty--Close-->Closed",

			"confirm",
		),

		Row(
			"IPC.UnhandledMethod",

			"IPC",

			"Refusal",

			"E_IPC_METHOD",

			"dispatch-fallback",

			"report",
		),

		Row(
			"IPC.PayloadMismatch",

			"IPC",

			"Error",

			"E_IPC_PAYLOAD",

			"decode",

			"refuse",
		),

		Row(
			"ExtensionHost.ActivateFailed",

			"ExtensionHost",

			"Error",

			"E_EXT_ACTIVATE",

			"Starting--Activate-->Active",

			"report",
		),

		Row(
			"ExtensionHost.Crash",

			"ExtensionHost",

			"Error",

			"E_EXT_CRASH",

			"Active--Crash-->Crashed",

			"restart-or-report",
		),

		Row(
			"Configuration.InvalidValue",

			"Configuration",

			"Refusal",

			"E_CFG_VALUE",

			"Loaded--Update-->Updated",

			"refuse",
		),

		Row(
			"Storage.Corrupt",

			"Storage",

			"Error",

			"E_STORAGE_CORRUPT",

			"Empty--Load-->Loaded",

			"reset",
		),

		Row(
			"Route.NoHandler",

			"Route",

			"Refusal",

			"E_ROUTE_HANDLER",

			"Undecided--Decide-->Routed",

			"stub",
		),

		Row(
			"Lifecycle.BeforeShutdownVeto",

			"Lifecycle",

			"Refusal",

			"E_LIFE_VETO",

			"ShuttingDown--Veto-->Eventually",

			"cancel",
		),

		Row(
			"Terminal.SpawnFailed",

			"Terminal",

			"Error",

			"E_TERM_SPAWN",

			"Terminal--Start-->Running",

			"report",
		),
	]
}

fn Row(
	ID:&str,

	Boundary:&str,

	Kind:&str,

	Code:&str,

	When:&str,

	Recovery:&str,
) -> Type {

	Type {
		Boundary:String::from(Boundary),

		Code:String::from(Code),

		Gate:String::from("cargo test -p Build"),

		ID:String::from(ID),

		Kind:String::from(Kind),

		Recovery:String::from(Recovery),

		When:String::from(When),
	}
}
