//! # LibraryStore::Snapshot: one open, every table in memory
//!
//! ## Contract
//!
//! - `Snapshot::Load` MUST open redb once and load `Service`, `Claim`, and
//!   `Artefact` into one value.
//! - `Emit_Load` MUST open redb once and load the emitter tables (`Rail`,
//!   `Subscription`, `Selection`, `Capability`, `Composition`, `Route`) into
//!   one value.
//! - `Emit_Load_Optional` MUST do the same but return `Ok(None)` when the store
//!   exists without an `Active` selection row (an unseeded/empty store), so
//!   build-script emitters can fall back to compiled-in defaults instead of
//!   failing the build.
//! - An absent store MUST be refused by name, never answered as empty.
//! - A row that does not decode MUST be reported with its table and key, never
//!   skipped.
//!
//! ## Limits
//!
//! - One open per snapshot; derivation works from the snapshot, not repeated
//!   I/O.
//! - Snapshot only; no writes.

use std::path::Path;

use redb::ReadableDatabase;

use Tabular::Table;

use crate::{Ask, Claim, Publish, Service};

/// Every table a consumer usually needs together, loaded once.
pub struct Type {

	pub Services:Vec<Service::Type>,

	pub Claims:Vec<Claim::Type>,

	pub Artefacts:Vec<Publish::Published>,
}

/// Every table the build-script emitters read together, loaded once.
pub struct Emit {

	pub Rails:Vec<crate::Rail::Type>,

	pub Subscriptions:Vec<crate::Subscription::Type>,

	pub Active:crate::Selection::Type,

	pub Capabilities:Vec<crate::Capability::Type>,

	pub Compositions:Vec<crate::Composition::Type>,

	pub Routes:Vec<crate::Route::Type>,
}

/// Load the emitter rows from one open of the store: the build scripts read
/// these tables together, so one read transaction replaces the six separate
/// opens the emitters used to make.
pub fn Emit_Load(Store:&Path) -> Result<Emit, String> {

	Emit_Load_Optional(Store)?.ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `Store select <store> \
			 <composition>`",
		)
	})
}

/// Load the emitter rows from one open of the store, returning `Ok(None)` when
/// the store exists but has no `Active` selection row (an unseeded/empty
/// store).
///
/// # Errors
///
/// Returns an error when the store file is absent, cannot be opened, or a
/// table row does not decode.
pub fn Emit_Load_Optional(Store:&Path) -> Result<Option<Emit>, String> {

	S!(Guard(
		Store.is_file(),

		format!(
			"store absent: `{}` - nothing has published yet",

			Store.display()
		)
	));

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Rails = Table_Rows::<crate::Rail::Type>(&Read, Table::Rail, "rail")?;

	let Subscriptions = Table_Rows::<crate::Subscription::Type>(
		&Read,

		Table::Subscription,

		"subscription",
	)?;

	let Some(Active) = Table_Rows::<crate::Selection::Type>(
		&Read,

		Table::Selection,

		"selection",
	)?
	.into_iter()
	.find(|Each| Each.ID == "Active") else {
		return Ok(None);
	};

	let Capabilities = Table_Rows::<crate::Capability::Type>(
		&Read,

		Table::Capability,

		"capability",
	)?;

	let Compositions = Table_Rows::<crate::Composition::Type>(
		&Read,

		Table::Composition,

		"composition",
	)?;

	let Routes =
		Table_Rows::<crate::Route::Type>(&Read, Table::Route, "route")?;

	Ok(Some(Emit {
		Active,
		Capabilities,
		Compositions,
		Rails,
		Routes,
		Subscriptions,
	}))
}

/// Parse every row of one table from an already-open read transaction.
fn Table_Rows<T:serde::de::DeserializeOwned + Send>(
	Read:&redb::ReadTransaction,

	At:redb::TableDefinition<'static, &'static str, &'static [u8]>,

	Name:&str,
) -> Result<Vec<T>, String> {

	let Row = Tabular::Row::Bytes(Read, At)?;

	Tabular::Row::Parse(Row, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("{Name} `{Key}`: {Problem}"))
	})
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

	let Inner = Tabular::Open::Read(Store)?;

	let Read = S!(Try(Inner.begin_read()))?;

	let Row = Tabular::Row::Bytes(&Read, Table::Service)?;

	let Services:Vec<Service::Type> =
		Tabular::Row::Parse(Row, |Key, Bytes| {
			S!(Spanned(serde_json::from_slice(Bytes), "service `{}`: {}", Key))
		})?;

	let Row = Tabular::Row::Bytes(&Read, Table::Claim)?;

	let Claims:Vec<Claim::Type> = Tabular::Row::Parse(Row, |Key, Bytes| {
		serde_json::from_slice(Bytes)
			.map_err(|Problem| format!("claim `{}`: {Problem}", Key))
	})?;

	let Artefacts = Ask::Row(&Read)?;

	Ok(Type { Artefacts, Claims, Services })
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Emit_Load_Optional_Returns_None_For_Unseeded_Store() {
		let Path = std::env::temp_dir().join(format!(
			"store-snapshot-unseeded-{}.redb",

			std::process::id()
		));

		let _ = std::fs::remove_file(&Path);

		{
			let Database =
				redb::Database::create(&Path).expect("create empty redb");

			drop(Database);
		}

		let Loaded = Emit_Load_Optional(&Path).expect("optional load");

		assert!(
			Loaded.is_none(),

			"a store without an Active selection row must yield Ok(None)"
		);

		assert!(
			Emit_Load(&Path).is_err(),

			"the strict loader keeps refusing an unseeded store"
		);

		let _ = std::fs::remove_file(&Path);
	}
}
