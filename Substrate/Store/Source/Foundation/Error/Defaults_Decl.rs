//! # LibraryStore::Foundation::Error::Defaults_Decl

pub(super) fn Fn() -> Vec<Type> {

	vec![
		Row::Fn(
			"Document.SaveError",

			"Document",

			"Error",

			"E_DOC_SAVE",

			"Dirty--SaveError-->Dirty",

			"retry-or-notify",
		),

		Row::Fn(
			"Document.DirtyOnClose",

			"Document",

			"Refusal",

			"E_DOC_DIRTY_CLOSE",

			"Dirty--Close-->Closed",

			"confirm",
		),

		Row::Fn(
			"IPC.UnhandledMethod",

			"IPC",

			"Refusal",

			"E_IPC_METHOD",

			"dispatch-fallback",

			"report",
		),

		Row::Fn(
			"IPC.PayloadMismatch",

			"IPC",

			"Error",

			"E_IPC_PAYLOAD",

			"decode",

			"refuse",
		),

		Row::Fn(
			"ExtensionHost.ActivateFailed",

			"ExtensionHost",

			"Error",

			"E_EXT_ACTIVATE",

			"Starting--Activate-->Active",

			"report",
		),

		Row::Fn(
			"ExtensionHost.Crash",

			"ExtensionHost",

			"Error",

			"E_EXT_CRASH",

			"Active--Crash-->Crashed",

			"restart-or-report",
		),

		Row::Fn(
			"Configuration.InvalidValue",

			"Configuration",

			"Refusal",

			"E_CFG_VALUE",

			"Loaded--Update-->Updated",

			"refuse",
		),

		Row::Fn(
			"Storage.Corrupt",

			"Storage",

			"Error",

			"E_STORAGE_CORRUPT",

			"Empty--Load-->Loaded",

			"reset",
		),

		Row::Fn(
			"Route.NoHandler",

			"Route",

			"Refusal",

			"E_ROUTE_HANDLER",

			"Undecided--Decide-->Routed",

			"stub",
		),

		Row::Fn(
			"Lifecycle.BeforeShutdownVeto",

			"Lifecycle",

			"Refusal",

			"E_LIFE_VETO",

			"ShuttingDown--Veto-->Eventually",

			"cancel",
		),

		Row::Fn(
			"Terminal.SpawnFailed",

			"Terminal",

			"Error",

			"E_TERM_SPAWN",

			"Terminal--Start-->Running",

			"report",
		),
	]
}

use super::*;
