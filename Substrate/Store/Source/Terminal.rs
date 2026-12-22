//! # LibraryStore::Terminal: every place the process can end, modelled as a fact
//!
//! ## Contract
//!
//! - `Terminal` rows `{ ID, Owner, Kind, Trigger, Code, Cleanup, Gate }` MUST
//!   record one exit boundary; `Trigger` is the call-site `path:line`;
//!   `Cleanup` is the ordered funnel steps; rows MUST be declared through
//!   `Family!`.
//! - A terminal without owner, kind, trigger or gate, or an empty cleanup step,
//!   MUST be refused.
//!
//! ## Limits
//!
//! - `Every_Exit_Is_Modelled` refuses an unmodelled call site; one funnel
//!   (`Exit::Fn`) runs cleanup.
//! - Declaration only; `Terminal_Consistent` gates it.

Family! {

	Terminal,

	Schema: "Land.Knowledge.Terminal/dev",

	Table: Terminal,

	Title: "Terminals",

	Projection: "terminals",

	Field {
		ID: String,

		Owner: String,

		Kind: String,

		Trigger: String,

		Code: String,

		Cleanup: Vec<String>,

		Gate: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Owner.is_empty()

			|| Each.Kind.is_empty()

			|| Each.Trigger.is_empty()

			|| Each.Gate.is_empty()

		{
			return Err(String::from(
				"a terminal needs an id, owner, kind, trigger and gate",
			));
		}

		if Each.Cleanup.iter().any(|Step| Step.is_empty()) {
			return Err(String::from(
				"a terminal cleanup step cannot be empty",
			));
		}

		Ok(())
	},

	Message: "every terminal has an id, owner, kind, trigger, code, gate and non-empty cleanup steps",
}

/// The terminal states the system declares today.
fn Defaults_Decl() -> Vec<Type> {

	let Steps = &[
		"RuntimeShutdown",

		"SchedulerShutdown",

		"SaveApplicationState",

		"DisposeTerminalsSafely",

		"FlushPendingOperations",
	];

	vec![
		Row(
			"WindowClose",

			"Mountain",

			"Close",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1254",

			"0",

			Steps,
		),

		Row(
			"ShutdownExit",

			"Mountain",

			"Shutdown",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1292",

			"0",

			&[],
		),

		Row(
			"CliErrorExit",

			"Mountain",

			"ExitCode",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:440",

			"1",

			&[],
		),

		Row(
			"HardKillCocoon",

			"Mountain",

			"Signal",

			"Element/Mountain/Configuration/Source/ProcessManagement/\
			 CocoonManagement/HardKillCocoon.rs:45",
			"SIGKILL",

			&[],
		),

		Row(
			"IPCNativeHostExit",

			"Mountain",

			"ExitCode",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 NativeHost/Exit.rs:39",
			"n",

			Steps,
		),

		Row(
			"IPCQuit",

			"Mountain",

			"Quit",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 NativeHost/Quit.rs:31",
			"0",

			Steps,
		),

		Row(
			"LifecycleShutdown",

			"Mountain",

			"Shutdown",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UI/\
			 LifecycleRequestShutdown.rs:28",
			"0",

			Steps,
		),

		Row(
			"SidecarFatal",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Main.rs:56",

			"1",

			&[],
		),

		Row(
			"SidecarDownloadFatal",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Bin/Download.rs:51",

			"1",

			&[],
		),

		Row(
			"SidecarServeFatal",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Serve.rs:51",

			"1",

			&[],
		),

		Row(
			"SidecarServeRunExit",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/CLI/Serve/Run.rs:189",

			"n",

			&[],
		),

		Row(
			"CliRunErrorExit",

			"Mountain",

			"ExitCode",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:463",

			"2",

			&[],
		),

		Row(
			"ExitRequestedClose",

			"Mountain",

			"Close",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1376",

			"0",

			Steps,
		),

		Row(
			"ShutdownDoneExit",

			"Mountain",

			"Shutdown",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1427",

			"0",

			Steps,
		),

		Row(
			"ServerChildKill",

			"Mountain",

			"Signal",

			"Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement.rs:421",

			"SIGKILL",

			&[],
		),

		Row(
			"ServeRunStatusExit",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/CLI/Serve/Run.rs:345",

			"n",

			&[],
		),

		Row(
			"SideCarCliErrorExit",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Main.rs:57",

			"1",

			&[],
		),
	]
}

fn Row(
	ID:&str,

	Owner:&str,

	Kind:&str,

	Trigger:&str,

	Code:&str,

	Cleanup:&[&str],
) -> Type {

	Type {
		Cleanup:Cleanup.iter().map(|Each| Each.to_string()).collect(),

		Code:String::from(Code),

		Gate:String::from("cargo test -p Build"),

		ID:String::from(ID),

		Kind:String::from(Kind),

		Owner:String::from(Owner),

		Trigger:String::from(Trigger),
	}
}
