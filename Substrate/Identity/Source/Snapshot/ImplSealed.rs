//! # Identity::Snapshot::ImplSealed: Snapshot is sealed
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for Snapshot::Struct`.
//!
//! ## Limits
//!
//! - Marker impl only.

impl super::super::Canonical::sealed::Sealed for super::IdentitySnapshotRow {}
