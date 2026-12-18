//! # Store::Snapshot: one open, every table in memory
//!
//! ## Contract
//!
//! - `Snapshot::Load` MUST open redb once and load `Service`, `Claim`, and `Artefact` into one value.
//! - An absent store MUST be refused by name, never answered as empty.
//! - A row that does not decode MUST be reported with its table and key, never skipped.
//!
//! ## Limits
//!
//! - One open per snapshot; derivation works from the snapshot, not repeated I/O.
//! - Snapshot only; no writes.

use std::path::Path;

use redb::ReadableDatabase;

use crate::{Ask, Claim, Publish, Service, Table};

/// Every table a consumer usually needs together, loaded once.
pub struct Type {
	pub Services:Vec<Service::Type>,

	pub Claims:Vec<Claim::Type>,

	pub Artefacts:Vec<Publish::Published>,
}

/// Load the snapshot from one open of the store.
pub fn Load(Store:&Path) -> Result<Type, String> {
	#[cfg(feature = "Console")]
	let Started = Console::Telemetry::Timestamp();

	let Outcome = Load_Inner(Store);

	#[cfg(feature = "Console")]
	{
		let Path_Attr = Store.display().to_string();

		let (ServicesAttr, ClaimsAttr, ArtefactsAttr) = match &Outcome {
			Ok(Snap) => {
				(
					Snap.Services.len().to_string(),
					Snap.Claims.len().to_string(),
					Snap.Artefacts.len().to_string(),
				)
			},

			Err(_) => (String::from("0"), String::from("0"), String::from("0")),
		};

		Console::Telemetry::Span(
			"store.snapshot.load",
			"store",
			Started,
			Console::Telemetry::Timestamp(),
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
	S!(Guard(
		Store.is_file(),
		format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		)
	));

	let Inner = crate::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Row = crate::Row::Bytes(&Read, Table::Service)?;

	let mut Services:Vec<Service::Type> =
		crate::Row::Parse(Row, |Key, Bytes| {
			S!(Spanned(serde_json::from_slice(Bytes), "service `{}`: {}", Key))
		})?;

	Services.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let Row = crate::Row::Bytes(&Read, Table::Claim)?;

	let mut Claims:Vec<Claim::Type> =
		crate::Row::Parse(Row, |Key, Bytes| {
			serde_json::from_slice(Bytes)
				.map_err(|Problem| format!("claim `{}`: {Problem}", Key))
		})?;

	Claims.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let Artefacts = Ask::Row(&Read)?;

	Ok(Type { Services, Claims, Artefacts })
}
