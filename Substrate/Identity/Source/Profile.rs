//! # Identity::Profile: how one value becomes canonical bytes
//!
//! ## Contract
//!
//! - `IdentityProfile` names the two published profiles: `Declared`
//!   (declaration order, `0x0A` separator) and `Sorted` (sorted keys, `0x00`
//!   separator).
//! - `Name(&self) -> &'static str`: returns the profile name used in a schema-2
//!   domain namespace.
//! - `Separator(&self) -> u8`: returns the one byte between the domain and the
//!   canonical value.
//! - `Canonical(&self, <Value>) -> Error::Result::ErrorResultType<String>`:
//!   encodes a JSON tree under the profile; `Declared` serialises it as it
//!   stands and `Sorted` uses `Encoding::Fn`.
//! - `Contract(&self, <Domain>, <Value>) ->
//!   Error::Result::ErrorResultType<Digest::IdentityDigest>`: seals a recorded
//!   foreign domain and a JSON tree.
//! - `MUST` keep each profile's separator part of its contract rather than a
//!   formatting choice.
//! - `MUST` support only `Declared` and `Sorted`; a third profile would need
//!   its own vectors before it could be named (mechanism: closed
//!   `IdentityProfile`).
//!
//! ## Limits
//!
//! - `Declared` does not sort object keys or validate portable integers; it
//!   serialises the tree as it stands.
//! - A profile is only the encoding contract; domain names live in `Domain`.
//!
//! Implementation detail: `Name` and `Separator` are read by `Domain::Name`
//! and `Seal` alone.
//!
//! Cohesive mechanism: `IdentityProfile` and `Encoding::Fn` publish one profile
//! contract and cannot diverge.
//!
//! Schema index: this file holds `Profile::IdentityProfile` and declares its
//! children.

pub mod Canonical;

pub mod Contract;

pub mod Encoding;

pub mod Name;

pub mod Separator;

/// One published canonicalisation contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IdentityProfile {
	/// Declaration order, compact JSON, the `0x0A` separator - the v1 contract.
	Declared,

	/// Sorted object keys, compact JSON, the `0x00` separator.
	Sorted,
}

// Carrier subject Kind for one canonicalisation profile row.
Carrier::Define_Container_Kind!(
	ProfileKind,
	"IdentityProfile",
	IdentityProfile
);

/// Canonical Container row carrying one canonicalisation profile row as its
/// Body.
pub type ProfileContainer = Carrier::Container<ProfileKind>;

/// Canonical Item-role alias for one canonicalisation profile row Container
/// row.
pub type ProfileNotice = Carrier::Notice<ProfileKind>;

impl IdentityProfile {
	/// Wraps one canonicalisation profile row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> ProfileContainer {
		ProfileContainer::From_Body(NoticeID.into(), self.clone())
	}
}
