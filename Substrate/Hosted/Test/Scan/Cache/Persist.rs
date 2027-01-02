//! Hosted::Test::Scan::Cache::Persist: persisted parsed and directory metadata
//!
//! ## Contract
//!
//! - `DirectoryManifestPersistsHealsCorruptionAndCountsMetrics`: directory
//!   manifest persistence, corruption healing and metrics.
//! - `ParsedMetadataPersistsAcrossProcessCacheClear`: parsed metadata
//!   persists across process cache clear.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Persist/DirectoryManifestPersistsHealsCorruptionAndCountsMetrics.rs"]
pub mod DirectoryManifestPersistsHealsCorruptionAndCountsMetrics;

#[path = "Persist/ParsedMetadataPersistsAcrossProcessCacheClear.rs"]
pub mod ParsedMetadataPersistsAcrossProcessCacheClear;
