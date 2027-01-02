//! Hosted::Test::Scan::Cache::Collect: bounded collection of stale records and GC metrics
//!
//! ## Contract
//!
//! - `CollectAggregatesCorruptInvalidStaleAndDirectoryMetrics`: collection
//!   aggregates corrupt, invalid, stale and directory metrics.
//! - `CollectClassifiesMismatchedPathProducerRecords`: collection classifies
//!   mismatched path and producer records.
//! - `CollectCountsExpiredManagerEntriesInGcMetrics`: collection counts
//!   expired manager entries in GC metrics.
//! - `CollectCountsManagerCorruptRemovalInGcMetrics`: manager corrupt removal
//!   counted once in GC metrics.
//! - `CollectEvictsDirectoryManifestAfterDirectoryRemoval`: collection evicts
//!   directory manifest after removal.
//! - `CollectEvictsMultipleKindsForOneChangedFile`: collection evicts all
//!   parsed kinds of one changed file.
//! - `CollectEvictsStaleEntriesHealsCorruptionAndInvalidatesCrossOwnerInputs`:
//!   collection evicts stale rows, heals corruption and honors cross-owner
//!   invalidation.
//! - `CollectPreservesUnknownScanProducerAndNamespaceScopedInvalidation`:
//!   collection preserves unknown scan producers and foreign namespaces.
//! - `CollectUnboundCountsProcessPrunedAndLeavesGcKeptUnchanged`: unbound
//!   collection counts pruned records and keeps GC kept unchanged.
//! - `CollectUnboundPrunesStaleDirectoryProcessRecord`: unbound collection
//!   prunes stale directory process records.
//! - `CollectUnboundPrunesStaleProcessRecordsAndCountsMetrics`: unbound
//!   collection prunes stale process records.
//! - `CrossOwnerParsedKindsShareInvalidationAndGcMetrics`: cross-owner parsed
//!   kinds share invalidation and GC metrics.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Collect/CollectAggregatesCorruptInvalidStaleAndDirectoryMetrics.rs"]
pub mod CollectAggregatesCorruptInvalidStaleAndDirectoryMetrics;

#[path = "Collect/CollectClassifiesMismatchedPathProducerRecords.rs"]
pub mod CollectClassifiesMismatchedPathProducerRecords;

#[path = "Collect/CollectCountsExpiredManagerEntriesInGcMetrics.rs"]
pub mod CollectCountsExpiredManagerEntriesInGcMetrics;

#[path = "Collect/CollectCountsManagerCorruptRemovalInGcMetrics.rs"]
pub mod CollectCountsManagerCorruptRemovalInGcMetrics;

#[path = "Collect/CollectEvictsDirectoryManifestAfterDirectoryRemoval.rs"]
pub mod CollectEvictsDirectoryManifestAfterDirectoryRemoval;

#[path = "Collect/CollectEvictsMultipleKindsForOneChangedFile.rs"]
pub mod CollectEvictsMultipleKindsForOneChangedFile;

#[path = "Collect/CollectEvictsStaleEntriesHealsCorruptionAndInvalidatesCrossOwnerInputs.rs"]
pub mod CollectEvictsStaleEntriesHealsCorruptionAndInvalidatesCrossOwnerInputs;

#[path = "Collect/CollectPreservesUnknownScanProducerAndNamespaceScopedInvalidation.rs"]
pub mod CollectPreservesUnknownScanProducerAndNamespaceScopedInvalidation;

#[path = "Collect/CollectUnboundCountsProcessPrunedAndLeavesGcKeptUnchanged.rs"]
pub mod CollectUnboundCountsProcessPrunedAndLeavesGcKeptUnchanged;

#[path = "Collect/CollectUnboundPrunesStaleDirectoryProcessRecord.rs"]
pub mod CollectUnboundPrunesStaleDirectoryProcessRecord;

#[path = "Collect/CollectUnboundPrunesStaleProcessRecordsAndCountsMetrics.rs"]
pub mod CollectUnboundPrunesStaleProcessRecordsAndCountsMetrics;

#[path = "Collect/CrossOwnerParsedKindsShareInvalidationAndGcMetrics.rs"]
pub mod CrossOwnerParsedKindsShareInvalidationAndGcMetrics;
