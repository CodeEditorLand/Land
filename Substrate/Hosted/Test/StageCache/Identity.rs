//! # Hosted::Test::StageCache::Identity: identity keys and canonical output
//! digests
//!
//! ## Contract
//!
//! - `DigestOutputsIsOrderSensitiveAndMatchesRecordedMarker`: the canonical
//!   output digest is deterministic, order-sensitive and matches
//!   `Hosted::Digest::Parts` over the recorded `At` and `Digest` rows.
//! - `IdentityKeyChangesWithGeneratorInputAndConfiguration`: the key identity
//!   changes with generator/owner version, input digest and configuration
//!   digest; an incomplete identity is refused.
//! - `CacheFamilyKeysMatchLegacyKeyBytes`: `Hosted::Cache::Family` builders
//!   and `Hosted::Cache::Address` produce the exact legacy `Key::Of` key bytes
//!   for every family and the same validation error text.
//! - `DigestMaterialMatchesLegacyEncoding`: `Hosted::Digest::{Text, Parts,
//!   Certificate_Rows, Row_Map, Key_Parts}` keep the golden legacy encodings and
//!   equal the `RowSet::Digest` and `Key::Of` views.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Identity/DigestOutputsIsOrderSensitiveAndMatchesRecordedMarker.rs"]
pub mod DigestOutputsIsOrderSensitiveAndMatchesRecordedMarker;

#[path = "Identity/IdentityKeyChangesWithGeneratorInputAndConfiguration.rs"]
pub mod IdentityKeyChangesWithGeneratorInputAndConfiguration;

#[path = "Identity/CacheFamilyKeysMatchLegacyKeyBytes.rs"]
pub mod CacheFamilyKeysMatchLegacyKeyBytes;

#[path = "Identity/DigestMaterialMatchesLegacyEncoding.rs"]
pub mod DigestMaterialMatchesLegacyEncoding;
