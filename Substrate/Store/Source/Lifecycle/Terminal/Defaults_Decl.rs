//! # LibraryStore::Lifecycle::Terminal::Defaults_Decl
//!
//! Each row names a current exit boundary call site. Rows whose call site
//! disappeared in the Mountain/SideCar decomposition (`WindowClose`,
//! `ShutdownDoneExit`, `ServerChildKill`, `SidecarFatal`,
//! `SideCarCLIErrorExit`, `SidecarServeRunExit`) are retired by removing them
//! here; `Store Checks` replaces the table from `Defaults()` and `Write_Rows`
//! drops keys this list no longer owns.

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
			"ShutdownExit",
			"Mountain",
			"Shutdown",
			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs:206",
			"0",
			&[],
		),
		Row::Fn(
			"CLIErrorExit",
			"Mountain",
			"ExitCode",
			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs:428",
			"1",
			&[],
		),
		Row::Fn(
			"HardKillCocoon",
			"Mountain",
			"Signal",
			"Element/Mountain/Configuration/Source/ProcessManagement/\
			 CocoonManagement/Lifecycle/HardKillCocoon.rs:17",
			"SIGKILL",
			&[],
		),
		Row::Fn(
			"IPCNativeHostExit",
			"Mountain",
			"ExitCode",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 Native/NativeHost/Host/Process/Exit.rs:34",
			"n",
			Steps,
		),
		Row::Fn(
			"IPCQuit",
			"Mountain",
			"Quit",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 Native/NativeHost/Host/Process/Quit.rs:26",
			"0",
			Steps,
		),
		Row::Fn(
			"LifecycleShutdown",
			"Mountain",
			"Shutdown",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 Editor/UI/Lifecycle/LifecycleRequestShutdown.rs:25",
			"0",
			Steps,
		),
		Row::Fn(
			"SidecarDownloadFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Bin/Download.rs:46",
			"1",
			&[],
		),
		Row::Fn(
			"SidecarServeFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/Serve.rs:46",
			"1",
			&[],
		),
		Row::Fn(
			"CLIRunErrorExit",
			"Mountain",
			"ExitCode",
			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs:484",
			"2",
			&[],
		),
		Row::Fn(
			"ExitRequestedClose",
			"Mountain",
			"Close",
			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs:114",
			"0",
			Steps,
		),
		Row::Fn(
			"ServeRunStatusExit",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Configuration/Source/CLI/Serve/Run.rs:83",
			"n",
			&[],
		),
		Row::Fn(
			"UpdateQuitAndInstall",
			"Mountain",
			"Quit",
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 UserData/Update/QuitAndInstall.rs:35",
			"0",
			Steps,
		),
	]
}

use super::*;
