//! # Store::Terminal: every place the process can end, modelled as a fact
//!
//! ## Contract
//!
//! - `Terminal` rows `{ Id, Owner, Kind, Trigger, Code, Cleanup, Gate }` MUST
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
		Id: String,

		Owner: String,

		Kind: String,

		Trigger: String,

		Code: String,

		Cleanup: Vec<String>,

		Gate: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()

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
			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1156",
			"0",
			Steps,
		),
		Row(
			"ShutdownExit",
			"Mountain",
			"Shutdown",
			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1193",
			"0",
			&[],
		),
		Row(
			"RuntimePanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:429",
			"panic",
			&[],
		),
		Row(
			"AppBuildPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1125",
			"panic",
			&[],
		),
		Row(
			"WindowUrlPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Configuration/Source/Binary/Build/WindowBuild.\
			 rs:53",
			"panic",
			&[],
		),
		Row(
			"WindowBuildPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Configuration/Source/Binary/Build/WindowBuild.\
			 rs:243",
			"panic",
			&[],
		),
		Row(
			"PortPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Configuration/Source/Binary/Initialize/\
			 PortSelector.rs:48",
			"panic",
			&[],
		),
		Row(
			"IPCNativeHostExit",
			"Mountain",
			"ExitCode",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 NativeHost/Exit.rs:29",
			"n",
			Steps,
		),
		Row(
			"IPCQuit",
			"Mountain",
			"Quit",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 NativeHost/Quit.rs:25",
			"0",
			Steps,
		),
		Row(
			"LifecycleShutdown",
			"Mountain",
			"Shutdown",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UI/\
			 LifecycleRequestShutdown.rs:16",
			"0",
			Steps,
		),
		Row(
			"SidecarFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Main.rs:46",
			"1",
			&[],
		),
		Row(
			"SidecarDownloadFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Download.rs:1233",
			"1",
			&[],
		),
		Row(
			"SidecarServeUsage",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Serve.rs:189",
			"2",
			&[],
		),
		Row(
			"SidecarServeFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Serve.rs:199",
			"2",
			&[],
		),
		Row(
			"SidecarServeMissing",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Serve.rs:210",
			"2",
			&[],
		),
		Row(
			"SidecarServeStartFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Serve.rs:216",
			"1",
			&[],
		),
		Row(
			"SidecarServeStatusFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Serve.rs:235",
			"1",
			&[],
		),
		Row(
			"SidecarServeStopFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Serve.rs:244",
			"1",
			&[],
		),
	]
}

fn Row(
	Id:&str,

	Owner:&str,

	Kind:&str,

	Trigger:&str,

	Code:&str,

	Cleanup:&[&str],
) -> Type {
	Type {
		Id:String::from(Id),

		Owner:String::from(Owner),

		Kind:String::from(Kind),

		Trigger:String::from(Trigger),

		Code:String::from(Code),

		Cleanup:Cleanup.iter().map(|Each| Each.to_string()).collect(),

		Gate:String::from("cargo test -p Build"),
	}
}
