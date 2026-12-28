//! # Hosted::FactScan::Store::Write: atomic immutable record write
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Record>) -> Result<bool, String>`: refuses a record
//!   whose `Schema` is not `FactScan::Schema`; encodes the record once; returns
//!   `Ok(false)` when the record path already holds exactly these bytes;
//!   otherwise writes them to a unique temporary sibling
//!   (`<Key>.<pid>.<n>.tmp`) and renames it onto the record path, returning
//!   `Ok(true)`.
//! - `MUST` replace an existing record only when its bytes differ (a corrupt or
//!   truncated record under the same key is healed); a concurrent writer that
//!   stored the identical bytes turns the race into `Ok(false)`.
//! - `MUST` remove its temporary file on every failure; `MUST NOT` leave a
//!   partially written `<Key>.json` visible.
//!
//! ## Limits
//!
//! - No fsync: a crash may lose a record, which only costs a recomputation.
//! - A failed write is reported to the caller, which counts it and keeps the
//!   computed value.
//! - On Windows a differing existing record is removed before the retried
//!   rename; a reader in that window sees a miss, never a partial record.

use std::sync::atomic::{AtomicU64, Ordering};

/// Unique counter for temporary sibling names within this process.
static NEXT:AtomicU64 = AtomicU64::new(0);

/// Write one record atomically, healing a differing record under the same key.
pub fn Fn<Payload:serde::Serialize>(
	Configuration:&super::super::Configuration::Struct,

	Record:&super::super::Record::Struct<Payload>,
) -> Result<bool, String> {

	if Record.Schema != super::super::Schema {
		return Err(format!(
			"cache record {} has schema {} not {}",

			Record.Key,

			Record.Schema,

			super::super::Schema
		));
	}

	let Path = super::Path::Fn(Configuration, &Record.Key);

	let Bytes = serde_json::to_vec(Record)
		.map_err(|Why| format!("cache encode {}: {Why}", Record.Key))?;

	if let Ok(Existing) = std::fs::read(&Path) {
		if Existing == Bytes {
			return Ok(false);
		}
	}

	let Parent = Path.parent().ok_or_else(|| {
		format!("cache record {} has no parent", Path.display())
	})?;

	std::fs::create_dir_all(Parent)
		.map_err(|Why| format!("cache dir {}: {Why}", Parent.display()))?;

	let Unique = NEXT.fetch_add(1, Ordering::Relaxed);

	let Temp = Parent.join(format!(
		"{}.{}.{Unique}.tmp",

		Record.Key,

		std::process::id()
	));

	if let Err(Why) = std::fs::write(&Temp, &Bytes) {
		let _ = std::fs::remove_file(&Temp);

		return Err(format!("cache write {}: {Why}", Temp.display()));
	}

	match std::fs::rename(&Temp, &Path) {
		Ok(()) => Ok(true),

		Err(First) => {
			// Windows refuses to rename onto an existing file. A concurrent
			// writer may have stored the identical record; otherwise remove
			// the differing (corrupt) record once and retry.
			if let Ok(Existing) = std::fs::read(&Path) {
				if Existing == Bytes {
					let _ = std::fs::remove_file(&Temp);

					return Ok(false);
				}
			}

			if let Err(Remove) = std::fs::remove_file(&Path) {
				if Remove.kind() != std::io::ErrorKind::NotFound {
					let _ = std::fs::remove_file(&Temp);

					return Err(format!(
						"cache replace {}: rename failed: {First}; remove \
						 failed: {Remove}",
						Path.display()
					));
				}
			}

			match std::fs::rename(&Temp, &Path) {
				Ok(()) => Ok(true),

				Err(Second) => {
					let _ = std::fs::remove_file(&Temp);

					Err(format!(
						"cache replace {}: rename failed: {First}; retry: \
						 {Second}",
						Path.display()
					))
				},
			}
		},
	}
}
