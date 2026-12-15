//! # Store::Need: why the system needs a tool, and the only door to it
//!
//! ## What this is
//!
//! `Need` rows: `{ Tool, Use, Reason, Gate }`. One row per tool/dependency the
//! system uses; `Use` names the single sanctioned wrapper (the sealed `Use!`
//! module), so nothing calls the raw crate directly.
//!
//! ## Why it exists
//!
//! PROTECT.md: every usage/flow (past, present, future, x N) has a Need and
//! goes through one Use door, so coupling stays hub-and-spoke through typed
//! records and never becomes direct crate-to-crate imports (no spaghetti, no
//! backtracking).
//!
//! ## What it refuses
//!
//! - A Need without a tool, use, reason or gate: refused at write.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Need/dev";

/// One tool the system needs and the single door to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The tool / crate / binary (e.g. `ast-grep`).
	pub Tool:String,

	/// The one sanctioned wrapper (the sealed `Use!` module).
	pub Use:String,

	pub Reason:String,

	/// The gate that decides the need.
	pub Gate:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Tool.clone() }
}

/// The needs the system declares today.
pub fn Defaults() -> Vec<Type> {
	vec![Type {
		Tool:String::from("ast-grep"),

		Use:String::from("Use::ast_grep"),

		Reason:String::from("structural AST search and rewrite queries"),

		Gate:String::from("cargo test -p Build"),
	}]
}

/// Replace the need table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At =
			Write.open_table(Table::Need).map_err(|Each| format!("{Each}"))?;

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
			if Each.Tool.is_empty()
				|| Each.Use.is_empty()
				|| Each.Reason.is_empty()
				|| Each.Gate.is_empty()
			{
				return Err(String::from(
					"a need needs a tool, a use, a reason and a gate",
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

/// Every need the store holds, sorted by tool.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Need) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("need `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
