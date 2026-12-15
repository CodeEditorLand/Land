//! # Store::Terminal: every place the process can end, modelled as a fact
//!
//! ## What this is
//!
//! `Terminal` rows: `{ Id, Owner, Kind, Trigger, Code, Cleanup, Gate }`. One
//! row per exit boundary in Mountain, Cocoon and SideCar; `Trigger` is the
//! `path:line` of the call site, `Cleanup` the ordered steps the funnel runs.
//!
//! ## Why it exists
//!
//! Exits were scattered across `app_handle.exit`, `std::process::exit`,
//! `process.exit` and `expect("FATAL")`. Modelling them makes the set closed:
//! `Every_Exit_Is_Modelled` refuses an unmodelled call site, and one funnel
//! (`Exit::Fn`) runs the declared cleanup.
//!
//! ## What it refuses
//!
//! - A terminal without an owner, kind, trigger or gate.
//! - A cleanup step that is empty.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Terminal/dev";

/// One terminal state: where the process can end and what it cleans up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	/// `Mountain` | `Cocoon` | `SideCar`.
	pub Owner:String,

	/// `Quit` | `ExitCode` | `Close` | `Shutdown` | `Panic` | `Signal`.
	pub Kind:String,

	/// `path:line` of the call site relative to the Land root.
	pub Trigger:String,

	/// Exit code, `panic` or `signal`.
	pub Code:String,

	/// Ordered cleanup steps the funnel runs before exit.
	pub Cleanup:Vec<String>,

	pub Gate:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
}

/// The terminal states the system declares today.
pub fn Defaults() -> Vec<Type> {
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
			"Element/Mountain/Source/Binary/Main/Entry.rs:1172",
			"0",
			Steps,
		),
		Row(
			"ShutdownExit",
			"Mountain",
			"Shutdown",
			"Element/Mountain/Source/Binary/Main/Entry.rs:1209",
			"0",
			&[],
		),
		Row(
			"RuntimePanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Source/Binary/Main/Entry.rs:429",
			"panic",
			&[],
		),
		Row(
			"AppBuildPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Source/Binary/Main/Entry.rs:1125",
			"panic",
			&[],
		),
		Row(
			"WindowUrlPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Source/Binary/Build/WindowBuild.rs:53",
			"panic",
			&[],
		),
		Row(
			"WindowBuildPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Source/Binary/Build/WindowBuild.rs:243",
			"panic",
			&[],
		),
		Row(
			"PortPanic",
			"Mountain",
			"Panic",
			"Element/Mountain/Source/Binary/Initialize/PortSelector.rs:48",
			"panic",
			&[],
		),
		Row(
			"IpcNativeHostExit",
			"Mountain",
			"ExitCode",
			"Element/Mountain/Source/IPC/WindServiceHandlers/NativeHost/Exit.\
			 rs:23",
			"n",
			Steps,
		),
		Row(
			"IpcQuit",
			"Mountain",
			"Quit",
			"Element/Mountain/Source/IPC/WindServiceHandlers/NativeHost/Quit.\
			 rs:17",
			"0",
			Steps,
		),
		Row(
			"LifecycleShutdown",
			"Mountain",
			"Shutdown",
			"Element/Mountain/Source/IPC/WindServiceHandlers/UI/\
			 LifecycleRequestShutdown.rs:7",
			"0",
			Steps,
		),
		Row(
			"HardKillCocoon",
			"Mountain",
			"Signal",
			"Element/Mountain/Source/ProcessManagement/CocoonManagement/\
			 HardKillCocoon.rs:31",
			"SIGKILL",
			&[],
		),
		Row(
			"CocoonExit0",
			"Cocoon",
			"ExitCode",
			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts:554",
			"0",
			&[],
		),
		Row(
			"CocoonFatal1",
			"Cocoon",
			"ExitCode",
			"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts:588",
			"1",
			&[],
		),
		Row(
			"CocoonBootstrapFatal",
			"Cocoon",
			"ExitCode",
			"Element/Cocoon/Source/Service/Effect/Bootstrap.ts:537",
			"1",
			&[],
		),
		Row(
			"SidecarFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Source/Main.rs:39",
			"1",
			&[],
		),
		Row(
			"SidecarDownloadFatal",
			"SideCar",
			"ExitCode",
			"Element/SideCar/Source/Download.rs:1250",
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

/// Replace the terminal table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Terminal)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Rows {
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

			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every terminal state the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let Rows = crate::Rows::Bytes(&Read, Table::Terminal)?;

	let mut Out:Vec<Type> = crate::Rows::Parse(Rows, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("terminal `{}`: {Problem}", Key))
	})?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
