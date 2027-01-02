//! Hosted::Test::StageCache::Probe: probe decisions, stale identities and corrupt markers
//!
//! ## Contract
//!
//! - `ProbeExplainsStaleIdentityFromPreviousMarker`: stale input,
//!   configuration and generator identities are explained from the previous
//!   marker, and a rewritten slot never lets the old identity hit.
//! - `ProbeRejectsCorruptAndPoisonedMarkers`: corrupt entry bytes, a wrongly
//!   typed payload, a foreign schema, a payload with another identity, a
//!   tampered output digest, rewritten output rows with a consistent digest,
//!   an empty output list and a marker with a mismatched output digest are
//!   misses; `Record` refuses empty or inconsistent markers and heals the
//!   slot.
//! - `ProbeReportsColdThenHitThenOutputReasons`: cold miss, recorded hit,
//!   changed output and missing output are distinguished.
//! - `ProbeReportsDisabledCacheAndRecordRefuses`: with `LAND_REACTOR_BUILD=0`
//!   the probe is `Uncached`/`Cache_Disabled`, `Record` writes nothing and
//!   the slot stays absent.
//! - `ProbeReportsEvictedEntriesAsMissAndRebuilds`: explicit eviction, clear
//!   and capacity collection make the stage miss; a re-record hits again.
//! - `ProbeReportsInterruptedWriteAndIgnoresTempSiblings`: a stale manager
//!   temp sibling is ignored by a hit and swept by collection; an absent or
//!   truncated entry is a miss that `Record` heals; a partial sibling output
//!   never hides a missing recorded output.
//! - `ProbeReportsMissingCorruptOutputsAndPartialRegeneration`: removing,
//!   corrupting or replacing a declared output with a directory misses; a
//!   partial regeneration recorded with an empty digest for a missing output
//!   misses; `Files_Current(&[])` and an empty recorded list are `Missing`.
//! - `ProbeReportsUncacheableIdentity`: an incomplete or unsafe identity is
//!   uncacheable and never recorded.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Probe/ProbeExplainsStaleIdentityFromPreviousMarker.rs"]
pub mod ProbeExplainsStaleIdentityFromPreviousMarker;

#[path = "Probe/ProbeRejectsCorruptAndPoisonedMarkers.rs"]
pub mod ProbeRejectsCorruptAndPoisonedMarkers;

#[path = "Probe/ProbeReportsColdThenHitThenOutputReasons.rs"]
pub mod ProbeReportsColdThenHitThenOutputReasons;

#[path = "Probe/ProbeReportsDisabledCacheAndRecordRefuses.rs"]
pub mod ProbeReportsDisabledCacheAndRecordRefuses;

#[path = "Probe/ProbeReportsEvictedEntriesAsMissAndRebuilds.rs"]
pub mod ProbeReportsEvictedEntriesAsMissAndRebuilds;

#[path = "Probe/ProbeReportsInterruptedWriteAndIgnoresTempSiblings.rs"]
pub mod ProbeReportsInterruptedWriteAndIgnoresTempSiblings;

#[path = "Probe/ProbeReportsMissingCorruptOutputsAndPartialRegeneration.rs"]
pub mod ProbeReportsMissingCorruptOutputsAndPartialRegeneration;

#[path = "Probe/ProbeReportsUncacheableIdentity.rs"]
pub mod ProbeReportsUncacheableIdentity;
