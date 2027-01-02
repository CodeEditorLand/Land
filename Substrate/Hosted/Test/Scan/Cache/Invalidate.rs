//! # Hosted::Test::Scan::Cache::Invalidate: path, prefix, any and note-write
//! invalidation
//!
//! ## Contract
//!
//! - `InvalidateAnyBindsWorkspaceAndEvictsPersistentRecords`: invalidate-any
//!   binds the workspace and evicts persistent records.
//! - `InvalidateAnyBoundEvictsParsedRecordWithoutRebinding`: bound
//!   invalidate-any evicts without rebinding.
//! - `InvalidateAnyWithoutWorkspaceEvictsProcessRecord`: invalidate-any without
//!   a workspace evicts process records.
//! - `InvalidatePrefixUnboundEvictsProcessRecords`: unbound prefix invalidation
//!   evicts process records.
//! - `NoteWriteInvalidatesMultiplePathsAndParents`: note-write invalidates
//!   multiple paths and parent manifests.
//! - `NoteWriteRebindsAcrossWorkspaceRootsAndEvictsPersistentRows`: note-write
//!   rebinds workspace roots and evicts persistent rows.
//! - `NoteWriteRootParentInvalidatesManifestAndPreservesSiblingParsed`:
//!   note-write root parent invalidates manifest and preserves sibling parsed
//!   rows.
//! - `ParsedKindsInvalidateByPrefixAndDirectoryWriteAndCollectMetrics`: prefix,
//!   note-write and collection invalidation metrics.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Invalidate/InvalidateAnyBindsWorkspaceAndEvictsPersistentRecords.rs"]
pub mod InvalidateAnyBindsWorkspaceAndEvictsPersistentRecords;

#[path = "Invalidate/InvalidateAnyBoundEvictsParsedRecordWithoutRebinding.rs"]
pub mod InvalidateAnyBoundEvictsParsedRecordWithoutRebinding;

#[path = "Invalidate/InvalidateAnyWithoutWorkspaceEvictsProcessRecord.rs"]
pub mod InvalidateAnyWithoutWorkspaceEvictsProcessRecord;

#[path = "Invalidate/InvalidatePrefixUnboundEvictsProcessRecords.rs"]
pub mod InvalidatePrefixUnboundEvictsProcessRecords;

#[path = "Invalidate/NoteWriteInvalidatesMultiplePathsAndParents.rs"]
pub mod NoteWriteInvalidatesMultiplePathsAndParents;

#[path = "Invalidate/NoteWriteRebindsAcrossWorkspaceRootsAndEvictsPersistentRows.rs"]
pub mod NoteWriteRebindsAcrossWorkspaceRootsAndEvictsPersistentRows;

#[path = "Invalidate/NoteWriteRootParentInvalidatesManifestAndPreservesSiblingParsed.rs"]
pub mod NoteWriteRootParentInvalidatesManifestAndPreservesSiblingParsed;

#[path = "Invalidate/ParsedKindsInvalidateByPrefixAndDirectoryWriteAndCollectMetrics.rs"]
pub mod ParsedKindsInvalidateByPrefixAndDirectoryWriteAndCollectMetrics;
