//! # Store::Snapshot: one open, every table in memory
//!
//! ## What this is
//!
//! One redb open that loads the tables a consumer usually needs together -
//! `Service`, `Claim`, `Artefact` - into a single value.
//!
//! ## Why it exists
//!
//! Each reader (`Service::Read`, `Claim::Read`, `Ask::Fn`) opened the database
//! on its own, so a consumer asking three questions paid three opens and three
//! file reads. A snapshot opens once and answers from memory; a derivation
//! works from the snapshot, not from repeated I/O.
//!
//! ## What it refuses
//!
//! - An absent store: refused by name, never answered as empty.
//! - A row that does not decode: reported with its table and key, never
//!   skipped.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::{Ask, Claim, Publish, Service, Table};

/// Every table a consumer usually needs together, loaded once.
pub struct Type {
	pub Services:Vec<Service::Type>,

	pub Claims:Vec<Claim::Type>,

	pub Artefacts:Vec<Publish::Published>,
}

/// Load the snapshot from one open of the store.
pub fn Load(Store:&Path) -> Result<Type, String> {
	#[cfg(feature = "REPL")]
	let Started = REPL::Telemetry::Timestamp();

	let Outcome = Load_Inner(Store);

	#[cfg(feature = "REPL")]
	{
		let Path_Attr = Store.display().to_string();

		let (ServicesAttr, ClaimsAttr, ArtefactsAttr) = match &Outcome {
			Ok(Snap) => (
				Snap.Services.len().to_string(),
				Snap.Claims.len().to_string(),
				Snap.Artefacts.len().to_string(),
			),

			Err(_) => (
				String::from("0"),
				String::from("0"),
				String::from("0"),
			),
		};

		REPL::Telemetry::Span(
			"store.snapshot.load",
			"store",
			Started,
			REPL::Telemetry::Timestamp(),
			&[
				("store.path", Path_Attr.as_str()),
				("store.services", ServicesAttr.as_str()),
				("store.claims", ClaimsAttr.as_str()),
				("store.artefacts", ArtefactsAttr.as_str()),
			],
			Outcome.as_ref().err().map(|Each| Each.as_str()),
		);
	}

	Outcome
}

fn Load_Inner(Store:&Path) -> Result<Type, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let mut Services:Vec<Service::Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Service) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Service::Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| {
					format!("service `{}`: {Problem}", Key.value())
				})?;

			Services.push(One);
		}
	}

	Services.sort_by(|A, B| A.Key().cmp(B.Key()));

	let mut Claims:Vec<Claim::Type> = Vec::new();

	if let Ok(At) = Read.open_table(Table::Claim) {
		for Each in At.iter().map_err(|Problem| format!("{Problem}"))? {
			let (Key, Bytes) = Each.map_err(|Problem| format!("{Problem}"))?;

			let One:Claim::Type = serde_json::from_slice(Bytes.value())
				.map_err(|Problem| {
					format!("claim `{}`: {Problem}", Key.value())
				})?;

			Claims.push(One);
		}
	}

	Claims.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let Artefacts = Ask::Rows(&Read)?;

	Ok(Type { Services, Claims, Artefacts })
}
