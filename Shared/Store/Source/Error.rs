//! # Store::Error: tailored, boundary-specific error contracts
//!
//! ## What this is
//!
//! `Error` rows: `{ Id, Boundary, Kind, Code, When, Recovery, Gate }`. One row
//! per modelled runtime error a boundary can raise (Document.SaveError,
//! IPC.UnhandledMethod, ExtensionHost.Crash, ...), so a probe emits typed niche
//! errors, not generic panics.
//!
//! Declared through `Family!`: the struct, key, table read/write, validation
//! and `Error_Consistent` check all come from the one declaration below.
//!
//! ## What it refuses
//!
//! - An error without a boundary, kind or code.

Family! {

	Error,

	Schema: "Land.Knowledge.Error/dev",

	Table: Error,

	Title: "Errors",

	Projection: "errors",

	Fields {
		Id: String,

		Boundary: String,

		Kind: String,

		Code: String,

		When: String,

		Recovery: String,

		Gate: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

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
	Id:&str,

	Boundary:&str,

	Kind:&str,

	Code:&str,

	When:&str,

	Recovery:&str,
) -> Type {

	Type {
		Id:String::from(Id),

		Boundary:String::from(Boundary),

		Kind:String::from(Kind),

		Code:String::from(Code),

		When:String::from(When),

		Recovery:String::from(Recovery),

		Gate:String::from("cargo test -p Build"),
	}
}
