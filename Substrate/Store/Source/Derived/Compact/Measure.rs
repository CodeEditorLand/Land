//! # LibraryStore::Derived::Compact::Measure: measure one redb database's file usage
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Usage::Struct, String>` MUST refuse an absent store
//!   without creating it, open the database read-only through
//!   `Tabular::Storage::Open::Access::Read`, read redb's `DatabaseStats` and
//!   the on-disk file length, and return the measured usage.
//! - `MUST NOT` write, compact or hold the single-writer lock.
//!
//! ## Limits
//!
//! - redb 5.0.1 exposes database-wide stats only; there is no per-table page
//!   count inside one shared database file. `DatabaseStats` is computed by
//!   walking each table's btree, so one read-only stats pass is paid per
//!   evaluation while below-threshold and no-op databases avoid the writer open
//!   and compaction.

/// Measure one redb database's on-disk usage and free-page estimate.
pub fn Fn(Store:&Path) -> Result<Usage::Struct, String> {
	if !Store.is_file() {
		return Err(format!("store absent: `{}`", Store.display()));
	}

	let File_Bytes = std::fs::metadata(Store)
		.map_err(|Problem| {
			format!("measure store metadata `{}`: {Problem}", Store.display())
		})?
		.len();

	let Inner = Tabular::Storage::Open::Access::Read::Fn(Store)?;

	let Read = Inner
		.begin_read()
		.map_err(|Problem| format!("begin measure read: {Problem}"))?;

	let Stats = Read
		.stats()
		.map_err(|Problem| format!("measure store stats: {Problem}"))?;

	let Page_Bytes = Stats.page_size() as u64;

	let Allocated_Pages = Stats.allocated_pages();

	let Allocated_Bytes = Allocated_Pages.saturating_mul(Page_Bytes);

	let Reclaimable_Bytes =
		File_Bytes.saturating_sub(Page_Bytes).saturating_sub(Allocated_Bytes);

	let Free_Basis_Points = Hosted::Stage::Budget::Ratio_Basis_Points(
		File_Bytes,
		Reclaimable_Bytes,
	);

	let Write_Amplification_Basis_Points =
		Hosted::Stage::Budget::Ratio_Basis_Points(
			Reclaimable_Bytes,
			Allocated_Bytes,
		);

	Ok(Usage::Struct {
		File_Bytes,

		Page_Bytes,

		Allocated_Pages,

		Allocated_Bytes,

		Reclaimable_Bytes,

		Free_Basis_Points,

		Write_Amplification_Basis_Points,
	})
}

use std::path::Path;

use redb::ReadableDatabase;

use super::Usage;
