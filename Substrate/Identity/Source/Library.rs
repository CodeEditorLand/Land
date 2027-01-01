//! # Identity: the build identity a compilation can prove
//!
//! ## Contract
//!
//! - `Schema index:` declares the identity child modules and owns
//!   `IdentityIdentity`.
//! - `Template` declares the local `M!` lexeme (shared Factory shapes only).
//! - `Manifest::Fn(Package)`: reads `[package].name` and `[package].version`
//!   from `<Package>/Cargo.toml`.
//! - `IdentityIdentity`: the record a build states about itself, with schema,
//!   product, version and the four domain coverages.
//! - `IdentityKind`/`IdentityContainer`: the build identity record is the Body
//!   of one canonical `Carrier::Container<IdentityKind>` row;
//!   `Struct::Into_Container` wraps it with its identity and canonical Carrier
//!   slots (no parallel row root).
//! - Canonical Container rows (`Carrier::Container<Kind>` with `Container` and
//!   `Notice` aliases and `Into_Container`): `IdentityIdentity`
//!   (`IdentityKind`), `Evidence::IdentityEvidence` (`EvidenceKind`),
//!   `Snapshot::IdentitySnapshotRow` (`SnapshotKind`),
//!   `Snapshot::Entry::SnapshotEntryRow` (`EntryKind`),
//!   `Snapshot::Tree::SnapshotTree` (`TreeKind`),
//!   `Inventory::IdentityInventory` (`InventoryKind`),
//!   `Inventory::Environment::InventoryEnvironment` (`EnvironmentKind`),
//!   `Profile::IdentityProfile` (`ProfileKind`), `Schema::IdentitySchema`
//!   (`SchemaKind`), `Coverage::IdentityCoverageEnum` (`CoverageKind`),
//!   `Digest::IdentityDigest` (`DigestKind`),
//!   `Configuration::IdentityConfigurationRow` (`ConfigurationKind`),
//!   `BuildInfo::Model::Struct` (`BuildInfoKind`),
//!   `BuildInfo::Input::BuildInfoInputRow` (`BuildInfoInputKind`),
//!   `Render::Address::RenderAddress` (`RenderAddressKind`) and
//!   `Domain::Name::Type::DomainNameType` (`DomainNameKind`).
//! - Operational mechanism primitives and vocabularies (not Container rows):
//!   `Domain::Question::DomainQuestion`, `Inventory::Class::InventoryClass`,
//!   `Render::Projection::RenderProjection` and `Error::IdentityErrorEnum` are
//!   closed typed vocabularies; `Canonical::Value` and `sealed::Sealed` are the
//!   sealing contract; `Capture`, `Dependency`, `Fingerprint`, `Seal`,
//!   `Digest`, `Domain::Name`, `Manifest`, `Hex`, `Render` and `Emit` are the
//!   capture, sealing and rendering mechanisms.
//! - `Emit::Fn(Directives, Package)`: captures the identity for `Package` and
//!   sets the `LAND_BUILD_IDENTITY`/`_JSON` directives.
//! - `MUST` keep the field declaration order canonical: `Canonical` serialises
//!   exactly this sequence under `Declared` (mechanism: `Canonical::Value` impl
//!   on `IdentityIdentity`).
//! - `MUST` state each domain as `Coverage::Enum`, so an absent domain is
//!   `Unresolved` or `NotApplicable` rather than a missing field (mechanism:
//!   non-optional `Coverage::Enum` fields).
//! - Refuses an optional domain field (mechanism: type).
//!
//! ## Limits
//!
//! - Does not enforce digest validity or coverage decoding here; `Digest` and
//!   `Coverage` own those boundaries.
//! - Does not assemble or seal a record; `Capture` assembles and `Fingerprint`
//!   seals.
//! - Does not expose a builder or validator beyond the field values.
//!
//! Because: one crate owns the identity derivation, so `Maintain` and every
//! build script compile the same rules without a second copy.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Template;

pub mod Canonical;

pub mod BuildInfo;

pub mod Capture;

pub mod Configuration;

pub mod Coverage;

pub mod Dependency;

pub mod Digest;

pub mod Domain;

pub mod Emit;

pub mod Error;

pub mod Evidence;

pub mod Fingerprint;

pub mod Hex;

pub mod Inventory;

pub mod Manifest;

pub mod Profile;

pub mod Render;

pub mod Schema;

pub mod Seal;

pub mod Snapshot;

/// The record a build states about itself.
///
/// The declared version is in the record and therefore in the fingerprint. It
/// is not there because a version changes the compilation; it is there because
/// the record itself is compiled into the artifact, so a field that must not
/// move the bytes must not be in the record at all.
///
/// The order of the fields below is the canonical order: `Canonical` serialises
/// exactly this sequence under the `Declared` profile, so a field moved in this
/// declaration moves every published vector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityIdentity {
	/// The schema this record was written against.
	pub Schema: Schema::IdentitySchema,

	/// The product this build belongs to.
	pub Product: String,

	/// The declared compatibility version, copied from the manifest.
	pub Version: String,

	/// The source snapshot the build was made from.
	pub Revision: Coverage::IdentityCoverageEnum,

	/// The dependency resolution the build was made with.
	pub Dependency: Coverage::IdentityCoverageEnum,

	/// The selected implementations, or an explicit statement that none were.
	pub Composition: Coverage::IdentityCoverageEnum,

	/// The parameters governing the compilation.
	pub Configuration: Coverage::IdentityCoverageEnum,
}

impl Canonical::sealed::Sealed for IdentityIdentity {}

impl Canonical::Value for IdentityIdentity {}

// Carrier subject Kind for the build identity record.
Carrier::Define_Container_Kind!(IdentityKind, "Identity", IdentityIdentity);
/// Canonical Container row carrying one build identity record as its Body.
pub type IdentityContainer = Carrier::Container<IdentityKind>;
/// Canonical Item-role alias for one build identity Container row.
pub type IdentityNotice = Carrier::Notice<IdentityKind>;
impl IdentityIdentity {
	/// Wraps this build identity record in one canonical Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> IdentityContainer {
		IdentityContainer::From_Body(NoticeID.into(), self.clone())
	}
}

use serde::{Deserialize, Serialize};
