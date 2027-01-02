//! Hosted::Test::Scan::Cache::Integrity: corruption healing, invalid entry eviction and namespace survival
//!
//! ## Contract
//!
//! - `CacheIntegrityHealsTruncatedAndForeignEntriesAndCollectsMetrics`:
//!   truncated and foreign entries heal and collect metrics.
//! - `CollectEvictsInvalidScanEntryAndPreservesForeignNamespace`: collection
//!   evicts invalid scan entries and preserves foreign namespaces.
//! - `CollectKeepsValidEnvelopeWrongPayloadUntilRead`: collection keeps valid
//!   envelopes with wrong payloads until read.
//! - `PersistedCorruptPayloadsHealForParsedAndDirectoryRecords`: corrupt
//!   persisted payloads heal for parsed and directory records.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Integrity/CacheIntegrityHealsTruncatedAndForeignEntriesAndCollectsMetrics.rs"]
pub mod CacheIntegrityHealsTruncatedAndForeignEntriesAndCollectsMetrics;

#[path = "Integrity/CollectEvictsInvalidScanEntryAndPreservesForeignNamespace.rs"]
pub mod CollectEvictsInvalidScanEntryAndPreservesForeignNamespace;

#[path = "Integrity/CollectKeepsValidEnvelopeWrongPayloadUntilRead.rs"]
pub mod CollectKeepsValidEnvelopeWrongPayloadUntilRead;

#[path = "Integrity/PersistedCorruptPayloadsHealForParsedAndDirectoryRecords.rs"]
pub mod PersistedCorruptPayloadsHealForParsedAndDirectoryRecords;
