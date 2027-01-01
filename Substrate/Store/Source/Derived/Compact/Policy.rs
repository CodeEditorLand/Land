//! # LibraryStore::Derived::Compact::Policy: scheduler thresholds for reclaiming free pages
//!
//! ## Contract
//!
//! - `CompactPolicy`: `Minimum_Reclaimable_Bytes` is the minimum estimated free
//!   bytes Balanced compaction must be able to truncate before it is worth
//!   rewriting live pages; `Minimum_Free_Basis_Points` is the minimum free-page
//!   ratio of the file in basis points;
//!   `Maximum_Write_Amplification_Basis_Points` is the maximum live bytes
//!   rewritten per reclaimed byte, also in basis points.
//! - `Default()`: 1 MiB reclaimable floor, 10% free-page ratio and 10x write
//!   amplification cap. The 10% ratio keeps uncompacted bloat below the 15%
//!   size-baseline tolerance for the durable store; the 10x cap permits
//!   reclaiming at that ratio (about 9 live bytes per reclaimed byte) while
//!   rejecting rewrites that cost more. A doubled single-region
//!   `Knowledge.redb` (about 50% free pages, 1x write amplification) and a
//!   pruned cache database pass; warm caches at redb's steady-state fixed point
//!   have no reclaimable bytes and are skipped without a no-op compaction.
//!
//! ## Limits
//!
//! - Thresholds are static policy, not measured calibration; ratios use basis
//!   points (`10_000` = 100%).

/// Thresholds for one compaction scheduling decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactPolicy {
	/// Minimum estimated bytes reclaimable before compaction is worth its
	/// rewrite.
	pub Minimum_Reclaimable_Bytes: u64,

	/// Minimum free-page ratio of the file in basis points (`10_000` = 100%).
	pub Minimum_Free_Basis_Points: u32,

	/// Maximum live bytes rewritten per reclaimed byte in basis points
	/// (`10_000` = 1x).
	pub Maximum_Write_Amplification_Basis_Points: u32,
}

/// The default scheduler thresholds.
pub fn Default() -> CompactPolicy {
	CompactPolicy {
		Minimum_Reclaimable_Bytes: 1024 * 1024,

		Minimum_Free_Basis_Points: 1_000,

		Maximum_Write_Amplification_Basis_Points: 100_000,
	}
}
