//! # Identity::Snapshot::ImplSealed: Snapshot is sealed
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for Snapshot::IdentitySnapshotRow`.
//!
//! ## Limits
//!
//! - Marker impl only.

impl super::super::Canonical::sealed::Sealed for super::IdentitySnapshotRow {}
