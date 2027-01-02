//! # Hosted::Test::StageCache::Identity: identity keys and canonical output
//! digests
//!
//! ## Contract
//!
//! - `DigestOutputsIsOrderSensitiveAndMatchesRecordedMarker`: the canonical
//!   output digest is deterministic, order-sensitive and matches
//!   `Hosted::Stage::Digest_Parts` over the recorded `At` and `Digest` rows.
//! - `IdentityKeyChangesWithGeneratorInputAndConfiguration`: the key identity
//!   changes with generator/owner version, input digest and configuration
//!   digest; an incomplete identity is refused.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Identity/DigestOutputsIsOrderSensitiveAndMatchesRecordedMarker.rs"]
pub mod DigestOutputsIsOrderSensitiveAndMatchesRecordedMarker;

#[path = "Identity/IdentityKeyChangesWithGeneratorInputAndConfiguration.rs"]
pub mod IdentityKeyChangesWithGeneratorInputAndConfiguration;
