//! # LibraryStore::Derived::Compact::Usage: measured redb file usage and free-page estimate
//!
//! ## Contract
//!
//! - `CompactUsage`: the measured on-disk file length, redb page size, allocated
//!   pages and bytes, estimated reclaimable free bytes, free-page ratio in
//!   basis points and write amplification in basis points.
//! - `Reclaimable_Bytes` MUST be `File_Bytes` minus the super-header page and
//!   the allocated page bytes, saturating at zero: it is the upper bound
//!   Balanced compaction can truncate. Freed pages below the thresholds stay in
//!   redb's free-page tree and are reused by later writes.
//! - `Free_Basis_Points` MUST be `Reclaimable_Bytes / File_Bytes` in basis
//!   points through `Hosted::Stage::Budget::Ratio_Basis_Points`;
//!   `Write_Amplification_Basis_Points` MUST be `Allocated_Bytes /
//!   Reclaimable_Bytes` in basis points (live bytes rewritten per reclaimed
//!   byte) and `None` when nothing is reclaimable.
//! - `Line()` renders one tab-free `key=value` usage fragment; an absent ratio
//!   renders `none`.
//!
//! ## Limits
//!
//! - The estimate cannot see in-page fragmentation that Balanced compaction
//!   does not reclaim; `CompactionMode::Maximum` table packing stays out of
//!   scope to preserve task-394/396/401 semantics.

/// One measured redb database usage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactUsage {

	/// On-disk file length in bytes.
	pub File_Bytes:u64,

	/// redb page size in bytes.
	pub Page_Bytes:u64,

	/// Allocated data pages reported by redb.
	pub Allocated_Pages:u64,

	/// Allocated page bytes (`Allocated_Pages * Page_Bytes`).
	pub Allocated_Bytes:u64,

	/// Estimated bytes Balanced compaction can truncate from the file.
	pub Reclaimable_Bytes:u64,

	/// Free-page ratio of the file in basis points.
	pub Free_Basis_Points:Option<u32>,

	/// Live bytes rewritten per reclaimed byte in basis points.
	pub Write_Amplification_Basis_Points:Option<u32>,
}

impl CompactUsage {

	/// One tab-free `key=value` usage fragment.
	pub fn Line(&self) -> String {
		format!(
			"file_bytes={} page_bytes={} allocated_pages={} allocated_bytes={} reclaimable_bytes={} free_basis_points={} write_amplification_basis_points={}",

			self.File_Bytes,

			self.Page_Bytes,

			self.Allocated_Pages,

			self.Allocated_Bytes,

			self.Reclaimable_Bytes,

			Ratio(self.Free_Basis_Points),

			Ratio(self.Write_Amplification_Basis_Points),
		)
	}
}

fn Ratio(Value:Option<u32>) -> String {

	Value.map(|Each| Each.to_string()).unwrap_or_else(|| String::from("none"))
}
