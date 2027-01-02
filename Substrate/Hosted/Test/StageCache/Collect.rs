//! Hosted::Test::StageCache::Collect: collection, leases, dead-entry passes and retention
//!
//! ## Contract
//!
//! - `CollectKeepsDirectoryChildrenAndSectionObjects`: collection keeps the
//!   referenced directory manifest, its child file objects and section
//!   objects while the marker is leased, sweeps an unreferenced orphan, and
//!   removes them once the entry is evicted.
//! - `CollectRemovesOrphanObjectsAndRespectsLeases`: a leased entry refuses
//!   eviction and keeps its object referenced through `Collect`; after the
//!   lease drops, over-cap collection evicts the entry and its orphan object.
//! - `CollectWithDeadKeepSlotDoesNotBlockOtherDeadEntries`: with two dead
//!   entries, `Keep` protects only the kept slot; the other dead entry and
//!   its zero-grace object are removed, and the kept entry and object survive
//!   until a later unkept pass.
//! - `CollectWithDeadKeepsMultiOutputVirtualReportObjects`: a two-output
//!   scenario-style marker keeps its stored report object through `Collect`
//!   and leased or `Keep` dead passes, then evicts the marker and sweeps the
//!   object after lease release and without `Keep`.
//! - `CollectWithDeadRecordsSharedExpired`: a slot expired past `Max_Age` is
//!   collected and shared `Expired` and `Pruned` metrics record the removal.
//! - `CollectWithDeadRecordsSharedPrunedAndCorruptRemovals`: a dead slot and
//!   a corrupt slot are evicted together and shared `Evicted`,
//!   `Corrupt_Removed` and `Pruned` metrics record both.
//! - `CollectWithDeadRespectsLeaseAndKeepTogether`: three dead entries: a
//!   held lease and `Keep` protect two slots while the third and its
//!   zero-grace object are removed; releasing the lease and then `Keep`
//!   removes the rest.
//! - `CollectWithDeadRespectsLeasesKeepAndVirtualReportObjectRetention`: a
//!   verification report marker with a virtual report output keeps its report
//!   object alive through `Collect`; `Collect_With_Dead` refuses a leased
//!   slot and a `Keep` slot, then evicts the unleased and unkept marker and
//!   sweeps the report object with zero temp grace.
//! - `CollectWithDeadWritesStageCacheMetadataAndUsage`: `Collect_With_Dead`
//!   evicts the dead slot and its object, then stage-cache `Metadata` and
//!   `Usage` report the `stage-cache` label, collection counts and zero
//!   entries and objects.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own
//!   contract.

#[path = "Collect/CollectKeepsDirectoryChildrenAndSectionObjects.rs"]
pub mod CollectKeepsDirectoryChildrenAndSectionObjects;

#[path = "Collect/CollectRemovesOrphanObjectsAndRespectsLeases.rs"]
pub mod CollectRemovesOrphanObjectsAndRespectsLeases;

#[path = "Collect/CollectWithDeadKeepSlotDoesNotBlockOtherDeadEntries.rs"]
pub mod CollectWithDeadKeepSlotDoesNotBlockOtherDeadEntries;

#[path = "Collect/CollectWithDeadKeepsMultiOutputVirtualReportObjects.rs"]
pub mod CollectWithDeadKeepsMultiOutputVirtualReportObjects;

#[path = "Collect/CollectWithDeadRecordsSharedExpired.rs"]
pub mod CollectWithDeadRecordsSharedExpired;

#[path = "Collect/CollectWithDeadRecordsSharedPrunedAndCorruptRemovals.rs"]
pub mod CollectWithDeadRecordsSharedPrunedAndCorruptRemovals;

#[path = "Collect/CollectWithDeadRespectsLeaseAndKeepTogether.rs"]
pub mod CollectWithDeadRespectsLeaseAndKeepTogether;

#[path = "Collect/CollectWithDeadRespectsLeasesKeepAndVirtualReportObjectRetention.rs"]
pub mod CollectWithDeadRespectsLeasesKeepAndVirtualReportObjectRetention;

#[path = "Collect/CollectWithDeadWritesStageCacheMetadataAndUsage.rs"]
pub mod CollectWithDeadWritesStageCacheMetadataAndUsage;
