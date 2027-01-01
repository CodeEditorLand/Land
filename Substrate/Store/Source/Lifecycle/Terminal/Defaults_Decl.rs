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

			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs:209",

			"0",

			&[],
		),

		Row::Fn(
			"CLIErrorExit",

			"Mountain",

			"ExitCode",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs:431",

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

			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs:487",

			"2",

			&[],
		),

		Row::Fn(
			"ExitRequestedClose",

			"Mountain",

			"Close",

			"Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs:117",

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
			 UserData/Update/QuitAndInstall.rs:71",
			"0",

			Steps,
		),

		Row::Fn(
			"UpdateQuitAndInstallAir",

			"Mountain",

			"Quit",

			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
			 UserData/Update/QuitAndInstall.rs:56",
			"0",

			Steps,
		),

		Row::Fn(
			"CocoonWatchParentExit",

			"Cocoon",

			"Shutdown",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Lifecycle/\
			 Function/WatchParent.ts:29",
			"0",

			&[],
		),

		Row::Fn(
			"CocoonWireExitTerminate",

			"Cocoon",

			"Signal",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:814",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonWireExitInterrupt",

			"Cocoon",

			"Signal",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:820",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonWireExitTimeout",

			"Cocoon",

			"Timeout",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:832",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonListenExitTerminate",

			"Cocoon",

			"Signal",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:1083",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonListenExitInterrupt",

			"Cocoon",

			"Signal",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:1089",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonSocketExitTerminate",

			"Cocoon",

			"Signal",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:1105",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonSocketExitInterrupt",

			"Cocoon",

			"Signal",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:1111",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonSocketExitTimeout",

			"Cocoon",

			"Timeout",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/\
			 Main.ts:1130",
			"0",

			&["CocoonCleanup"],
		),

		Row::Fn(
			"CocoonStdioStdinEnd",

			"Cocoon",

			"Close",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Stdio/\
			 Entry/StdioChildEntry.ts:81",
			"0",

			&[],
		),

		Row::Fn(
			"CocoonStdioParentGone",

			"Cocoon",

			"Shutdown",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Stdio/\
			 Entry/StdioChildEntry.ts:95",
			"0",

			&[],
		),

		Row::Fn(
			"CocoonWorkerClose",

			"Cocoon",

			"Close",

			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/\
			 Entry/BrowserWorkerEntry.ts:64",
			"0",

			&[],
		),
	]
}

use super::*;
