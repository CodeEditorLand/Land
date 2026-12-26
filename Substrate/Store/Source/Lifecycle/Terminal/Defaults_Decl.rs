//! # LibraryStore::Lifecycle::Terminal::Defaults_Decl

/// The terminal states the system declares today.
pub(super) fn Fn() -> Vec<Type> {

	let Steps = &[
		"RuntimeShutdown",

		"SchedulerShutdown",

		"SaveApplicationState",

		"DisposeTerminalsSafely",

		"FlushPendingOperations",
	];

	vec![
		Row::Fn(
			"WindowClose",

			"Mountain",

			"Close",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1254",

			"0",

			Steps,
		),

		Row::Fn(
			"ShutdownExit",

			"Mountain",

			"Shutdown",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1292",

			"0",

			&[],
		),

		Row::Fn(
			"CliErrorExit",

			"Mountain",

			"ExitCode",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:440",

			"1",

			&[],
		),

		Row::Fn(
			"HardKillCocoon",

			"Mountain",

			"Signal",

			"Element/Mountain/Configuration/Source/ProcessManagement/\
			 CocoonManagement/HardKillCocoon.rs:45",
			"SIGKILL",

			&[],
		),

		Row::Fn(
			"IPCNativeHostExit",

			"Mountain",

			"ExitCode",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 NativeHost/Exit.rs:39",
			"n",

			Steps,
		),

		Row::Fn(
			"IPCQuit",

			"Mountain",

			"Quit",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 NativeHost/Quit.rs:31",
			"0",

			Steps,
		),

		Row::Fn(
			"LifecycleShutdown",

			"Mountain",

			"Shutdown",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UI/\
			 LifecycleRequestShutdown.rs:28",
			"0",

			Steps,
		),

		Row::Fn(
			"SidecarFatal",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Main.rs:56",

			"1",

			&[],
		),

		Row::Fn(
			"SidecarDownloadFatal",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Bin/Download.rs:51",

			"1",

			&[],
		),

		Row::Fn(
			"SidecarServeFatal",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Serve.rs:51",

			"1",

			&[],
		),

		Row::Fn(
			"SidecarServeRunExit",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/CLI/Serve/Run.rs:189",

			"n",

			&[],
		),

		Row::Fn(
			"CliRunErrorExit",

			"Mountain",

			"ExitCode",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:463",

			"2",

			&[],
		),

		Row::Fn(
			"ExitRequestedClose",

			"Mountain",

			"Close",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1376",

			"0",

			Steps,
		),

		Row::Fn(
			"ShutdownDoneExit",

			"Mountain",

			"Shutdown",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry.rs:1427",

			"0",

			Steps,
		),

		Row::Fn(
			"ServerChildKill",

			"Mountain",

			"Signal",

			"Element/Mountain/Configuration/Source/ProcessManagement/ServerManagement.rs:421",

			"SIGKILL",

			&[],
		),

		Row::Fn(
			"ServeRunStatusExit",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/CLI/Serve/Run.rs:345",

			"n",

			&[],
		),

		Row::Fn(
			"SideCarCliErrorExit",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Main.rs:57",

			"1",

			&[],
		),
	]
}

use super::*;
