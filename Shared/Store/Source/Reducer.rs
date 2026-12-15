//! # Store::Reducer: the registered reducers and what they read and write
//!
//! ## What this is
//!
//! `Reducer` rows: `{ Id, Element, Kind: Derive | Reduce, Reads, Writes }` -
//! the registry of reducers, global access metadata while the implementation
//! lives in the Element that owns it.
//!
//! ## Why it exists
//!
//! The REPL, the dispatcher and the gates list reducers from the store instead
//! of hard-coding them. `Kind::Derive` reads source and writes records;
//! `Kind::Reduce` reads records and writes state (rails, manifests,
//! diagnostics).
//!
//! ## What it refuses
//!
//! - A reducer without an id or element: refused at write.

use std::{collections::BTreeSet, path::Path};

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Reducer/dev";

/// One registered reducer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Element:String,

	/// `Derive` | `Reduce`.
	pub Kind:String,

	pub Reads:Vec<String>,

	pub Writes:Vec<String>,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
}

/// The reducers the kernel runs today.
macro_rules! Rows {

	($( ($Id:literal, $Element:literal, $Kind:literal, $Reads:expr, $Writes:expr) ),* $(,)?) => {
		vec![$( Type {
			Id:$Id.to_string(),

			Element:$Element.to_string(),

			Kind:$Kind.to_string(),

			Reads:$Reads.iter().map(|Each| Each.to_string()).collect(),

			Writes:$Writes.iter().map(|Each| Each.to_string()).collect(),
		} ),*]
	};
}

pub fn Defaults() -> Vec<Type> {
	Rows! {
		("Rail::Reduce", "Store", "Reduce", &["Rail", "Capability", "Composition", "Route", "Selection"], &["Rail", "Touch", "Reduction"]),

		("Manifest::Derive_From_Rails", "Store", "Reduce", &["Rail", "Capability", "Route", "Composition"], &["Manifest"]),

		("Cascade::Run", "Store", "Reduce", &["Rail", "Capability", "Composition", "Route", "Selection", "Subscription", "Manifest"], &["Rail", "Touch", "Reduction", "Manifest", "Diagnostic"]),

		("Check::Run", "Store", "Reduce", &["Rail", "Capability", "Composition", "Route", "Selection", "Subscription", "Manifest"], &["Diagnostic"]),

		("Keys::Collect", "Store", "Derive", &["Capability", "Composition", "Route", "Reducer", "Feature", "Check", "Requirement", "Subscription"], &["Keys", "Reduction"]),

		("Feature::Derive", "Store", "Derive", &["Capability", "Route", "Schema"], &["Feature", "Reduction"]),

		("Rest/Scan", "Rest", "Derive", &["Source"], &["Service", "Channel", "Schema", "Proxy", "Condition", "Command"]),

		("Rest/Model", "Rest", "Derive", &["Service", "Channel", "Schema", "Proxy", "Condition", "Command"], &["Requirement", "Receipt", "Model"]),
	}
}

/// Replace the reducer table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Reducer)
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
			if Each.Id.is_empty() || Each.Element.is_empty() {
				return Err(String::from(
					"a reducer needs an id and an element",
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

/// Every reducer the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Out:Vec<Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Reducer) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Type =
				serde_json::from_slice(Bytes.value()).map_err(|Problem| {
					format!("reducer `{}`: {Problem}", Key.value())
				})?;

			Out.push(One);
		}
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Dispatch one reducer by id: the single entry point for the REPL and any
/// caller. A reducer the table knows but this build does not implement is
/// refused by name, naming its Element and Kind; an id the table does not know
/// is refused too.
pub fn Run(Store:&Path, Id:&str) -> Result<String, String> {
	match Id {
		"Rail::Reduce" => {
			let Active = crate::Selection::Active(Store)?;

			let Capabilities = crate::Capability::Read(Store)?;

			let Compositions = crate::Composition::Read(Store)?;

			let Routes = crate::Route::Read(Store)?;

			let Existing = crate::Rail::Read(Store).unwrap_or_default();

			let (Rails, Touches) = crate::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Active.Composition,
				&Existing,
			)?;

			crate::Rail::Write(Store, &Rails)?;

			crate::Rail::Write_Touches(Store, &Touches)?;

			let Digest = crate::Model::Digest_Of(
				&Rails
					.iter()
					.map(|Each| format!("{}={}", Each.Id, Each.State))
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Touch_Keys:Vec<String> = Touches
				.iter()
				.map(|Each| format!("{}#{}", Each.Rail, Each.Seq))
				.collect();

			let Seq = crate::Reduction::Append(
				Store,
				"Rail::Reduce",
				&Digest,
				&Touch_Keys,
			)?;

			Ok(format!(
				"reduce Rail::Reduce -> {} rail(s), {} touch(es), reduction \
				 {:?}",
				Rails.len(),
				Touches.len(),
				Seq
			))
		},

		"Manifest::Derive_From_Rails" => {
			let Capabilities = crate::Capability::Read(Store)?;

			let Compositions = crate::Composition::Read(Store)?;

			let Routes = crate::Route::Read(Store)?;

			let Manifests:Vec<crate::Manifest::Type> = Compositions
				.iter()
				.map(|One| -> Result<crate::Manifest::Type, String> {
					let (Rails, _) = crate::Rail::Reduce(
						&Capabilities,
						&Compositions,
						&Routes,
						&One.Id,
						&[],
					)?;

					Ok(crate::Manifest::Derive_From_Rails(
						One,
						&Rails,
						&Capabilities,
						&Routes,
					))
				})
				.collect::<Result<_, _>>()?;

			crate::Manifest::Write(Store, &Manifests)?;

			let Digest = crate::Model::Digest_Of(
				&Manifests
					.iter()
					.map(|Each| {
						format!(
							"{}|{}|{}",
							Each.Composition,
							Each.Included.join(","),
							Each.Forbidden.join(",")
						)
					})
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Seq = crate::Reduction::Append(
				Store,
				"Manifest::Derive_From_Rails",
				&Digest,
				&[],
			)?;

			Ok(format!(
				"reduce Manifest::Derive_From_Rails -> {} manifest(s), \
				 reduction {:?}",
				Manifests.len(),
				Seq
			))
		},

		"Check::Run" => {
			let Diagnostics = crate::Check::Run(Store)?;

			let Digest = crate::Model::Digest_Of(
				&Diagnostics
					.iter()
					.map(|Each| format!("{}@{}", Each.Check, Each.Subject))
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Seq =
				crate::Reduction::Append(Store, "Check::Run", &Digest, &[])?;

			let mut Out = format!(
				"reduce Check::Run -> {} diagnostic(s), reduction {:?}",
				Diagnostics.len(),
				Seq
			);

			for Each in &Diagnostics {
				Out.push_str(&format!(
					"\n{}[{}]: {} at {}",
					Each.Severity.to_lowercase(),
					Each.Check,
					Each.Message,
					Each.Subject
				));
			}

			Ok(Out)
		},

		"Keys::Collect" => {
			let Rows = crate::Keys::Collect(Store)?;

			crate::Keys::Write(Store, &Rows)?;

			let Families:BTreeSet<&str> =
				Rows.iter().map(|Each| Each.Family.as_str()).collect();

			let Digest = crate::Model::Digest_Of(
				&Rows
					.iter()
					.map(|Each| Each.Key())
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Seq =
				crate::Reduction::Append(Store, "Keys::Collect", &Digest, &[])?;

			Ok(format!(
				"derive Keys::Collect -> {} key(s) in {} families, reduction \
				 {:?}",
				Rows.len(),
				Families.len(),
				Seq
			))
		},

		"Feature::Derive" => {
			let Rows = crate::Feature::Derive(Store)?;

			crate::Feature::Write(Store, &Rows)?;

			let Holes:Vec<&str> = Rows
				.iter()
				.filter(|Each| Each.Type.is_empty())
				.map(|Each| Each.Id.as_str())
				.collect();

			let Digest = crate::Model::Digest_Of(
				&Rows
					.iter()
					.map(|Each| {
						format!("{}|{}|{}", Each.Id, Each.Element, Each.Type)
					})
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Seq = crate::Reduction::Append(
				Store,
				"Feature::Derive",
				&Digest,
				&[],
			)?;

			Ok(format!(
				"derive Feature::Derive -> {} feature(s), {} hole(s) [{}], \
				 reduction {:?}",
				Rows.len(),
				Holes.len(),
				Holes.join(", "),
				Seq
			))
		},

		"Cascade::Run" => {
			let Steps = crate::Cascade::Run(Store)?;

			if Steps.is_empty() {
				Ok(String::from(
					"reduce Cascade::Run -> at fixed point (no new reductions)",
				))
			} else {
				Ok(format!(
					"reduce Cascade::Run -> {} step(s): {}",
					Steps.len(),
					Steps.join(", ")
				))
			}
		},

		Other => {
			let Rows = Read(Store).unwrap_or_default();

			match Rows.iter().find(|Each| Each.Id == Other) {
				Some(One) => {
					Err(format!(
						"reducer `{Other}` is registered ({}, {}) but no \
						 dispatcher implements it in this build",
						One.Element, One.Kind
					))
				},

				None => {
					Err(format!("unknown reducer `{Other}` (try `reducers`)"))
				},
			}
		},
	}
}
