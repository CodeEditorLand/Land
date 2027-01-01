//! # LibraryStore::Derived::Compact::Measure: measure one redb database's file usage
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Usage::CompactUsage, String>` MUST refuse an absent
//!   store without creating it, open the shared single-writer handle through
//!   `Tabular::Storage::Open::Access::Write`, begin one empty write
//!   transaction, read redb's `DatabaseStats`, abort the transaction without
//!   committing and drop the handle; it never changes a row, commits or
//!   compacts.
//! - The on-disk file length plus the measured page usage derive
//!   `Usage::CompactUsage`.
//!
//! ## Limits
//!
//! - redb 5.0.1 exposes `DatabaseStats` only on `WriteTransaction` (not on
//!   `ReadTransaction`), so one empty aborted write transaction is the
//!   read-only-equivalent measurement; a live writer in another handle refuses
//!   the open and the evaluation reports the error.
//! - redb exposes database-wide stats only; there is no per-table page count
//!   inside one shared database file. `DatabaseStats` walks each table's btree,
//!   so one stats pass is paid per evaluation while below-threshold and no-op
//!   databases avoid the compaction itself.

/// Measure one redb database's on-disk usage and free-page estimate.
pub fn Fn(Store: &Path) -> Result<Usage::CompactUsage, String> {
	if !Store.is_file() {
		return Err(format!("store absent: `{}`", Store.display()));
	}

	let File_Bytes = std::fs::metadata(Store)
		.map_err(|Problem| {
			format!("measure store metadata `{}`: {Problem}", Store.display())
		})?
		.len();

	let DB = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	let Write = DB
		.begin_write()
		.map_err(|Problem| format!("begin measure write: {Problem}"))?;

	let Stats = Write
		.stats()
		.map_err(|Problem| format!("measure store stats: {Problem}"))?;

	Write
		.abort()
		.map_err(|Problem| format!("abort measure write: {Problem}"))?;

	drop(DB);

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

	Ok(Usage::CompactUsage {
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

use super::Usage;
