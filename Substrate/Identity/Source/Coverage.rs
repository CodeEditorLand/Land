//! # Identity::Coverage: how much of a domain was captured, and its digest
//!
//! ## Contract
//!
//! - `IdentityCoverageEnum`: four coverage states: `Complete(Digest)`,
//!   `Partial(Digest)`, `Unresolved` and `NotApplicable`.
//! - `Enum::Digest(&self) -> Option<&Digest::IdentityDigest>`: the digest for
//!   `Complete` and `Partial`, `None` otherwise.
//! - `Enum::Word(&self) -> &'static str`: the wire word for the variant.
//! - `MUST` carry a digest only in `Complete` and `Partial` (mechanism: enum
//!   variants; `Unresolved` and `NotApplicable` have no payload).
//! - `MUST` serialise as the v1 domain object with `Digest` and `Coverage` keys
//!   and decode through `Digest::Parse` (mechanism: `Serialize` and
//!   `Deserialize` impls).
//! - Refuses a non-digest under `Complete` or `Partial`, a non-empty digest
//!   under `Unresolved` or `NotApplicable`, and an unknown coverage word
//!   (mechanism: `Result` with `serde::de::Error::custom`).
//!
//! ## Limits
//!
//! - Does not express coverage as a percentage; four words only.
//! - Does not default a missing coverage.
//! - Does not accept a fifth word or a synonym.
//!
//! Because: a digest beside the coverage as a `String` let `Unresolved` and
//! `Complete` both carry an empty string, while the enum makes the digest an
//! argument of only the variants that have one.
//!
//! Implementation detail: `Wire`, `Held` and `Nothing` are used by the serde
//! implementations alone. The wire shape is the published v1 domain object,
//! which is why the coverage serialises as its domain rather than a bare
//! word.
//!
//! Schema index: this file holds `Coverage::IdentityCoverageEnum` and declares
//! its children.

pub mod Digest;

mod Held;

pub mod ImplDeserialize;

pub mod ImplSerialize;

mod Nothing;

mod Wire;

pub mod Word;

/// How much of one domain the capture established, with its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityCoverageEnum {
	/// Every input this domain claims was observed.
	Complete(super::Digest::IdentityDigest),

	/// Some inputs were observed and others are known to be missing.
	Partial(super::Digest::IdentityDigest),

	/// Nothing could be established, so the domain carries no digest.
	Unresolved,

	/// The domain does not apply to this build.
	NotApplicable,
}

// Carrier subject Kind for one domain coverage row.
Carrier::Define_Container_Kind!(
	CoverageKind,
	"IdentityCoverage",
	IdentityCoverageEnum
);

/// Canonical Container row carrying one domain coverage row as its Body.
pub type CoverageContainer = Carrier::Container<CoverageKind>;

/// Canonical Item-role alias for one domain coverage row Container row.
pub type CoverageNotice = Carrier::Notice<CoverageKind>;

impl IdentityCoverageEnum {
	/// Wraps one domain coverage row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> CoverageContainer {
		CoverageContainer::From_Body(NoticeID.into(), self.clone())
	}
}
