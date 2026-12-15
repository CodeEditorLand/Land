//! # Store::Error: tailored, boundary-specific error contracts
//!
//! ## What this is
//!
//! `Error` rows: `{ Id, Boundary, Kind, Code, When, Recovery, Gate }`. One row
//! per modelled runtime error a boundary can raise (Document.SaveError,
//! Ipc.UnhandledMethod, ExtensionHost.Crash, ...), so a probe emits typed niche
//! errors, not generic panics.
//!
//! ## What it refuses
//!
//! - An error without a boundary, kind or code.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

pub const SCHEMA:&str = "Land.Knowledge.Error/dev";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Boundary:String,

	pub Kind:String,

	pub Code:String,

	/// The state/transition where this error can be raised.
	pub When:String,

	pub Recovery:String,

	pub Gate:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
}

pub fn Defaults() -> Vec<Type> {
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
			"Ipc.UnhandledMethod",
			"Ipc",
			"Refusal",
			"E_IPC_METHOD",
			"dispatch-fallback",
			"report",
		),
		Row(
			"Ipc.PayloadMismatch",
			"Ipc",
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

pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At =
			Write.open_table(Table::Error).map_err(|Each| format!("{Each}"))?;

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
				|| Each.Boundary.is_empty()
				|| Each.Kind.is_empty()
				|| Each.Code.is_empty()
			{
				return Err(String::from(
					"an error needs an id, boundary, kind and code",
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

pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Error) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("error `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
