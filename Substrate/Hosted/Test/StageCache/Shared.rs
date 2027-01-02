//! Hosted::Test::StageCache::Shared: shared cache root and shared metrics
//!
//! ## Contract
//!
//! - `ProbeRecordAndProbeRestoreRecordSharedMetrics`: `Record`, hit and miss
//!   probes, `Probe_Restore` repair, corrupt entry reads and the disabled
//!   cache record the process-local shared `Writes`, `Hits`, `Misses`,
//!   `Repairs`, `Corrupt` and `Skips` metrics.
//! - `SharedRootResolvesWorktreesAndOverride`: a linked git worktree (`.git`
//!   pointer + `commondir`) resolves the same shared cache base as the main
//!   workspace, a plain checkout resolves its own workspace, and
//!   `LAND_SHARED_CACHE` overrides the base absolutely or relative to the
//!   shared workspace.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Shared/ProbeRecordAndProbeRestoreRecordSharedMetrics.rs"]
pub mod ProbeRecordAndProbeRestoreRecordSharedMetrics;

#[path = "Shared/SharedRootResolvesWorktreesAndOverride.rs"]
pub mod SharedRootResolvesWorktreesAndOverride;
