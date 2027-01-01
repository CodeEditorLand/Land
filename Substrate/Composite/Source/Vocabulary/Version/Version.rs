//! # Composite::Vocabulary::Version::Version: Version

/// One numeric `major.minor[.patch]` version.
#[derive(Debug, Clone)]
pub struct VersionVersion {
	/// Major component.
	pub Major: u32,

	/// Minor component.
	pub Minor: u32,

	/// Optional patch component; `None` and `Some(0)` compare equal.
	pub Patch: Option<u32>,
}

pub mod Check;

pub mod Compatible_With;

pub mod Digest;

pub mod ImplEq;

pub mod ImplOrd;

pub mod ImplPartialEq;

pub mod ImplPartialOrd;

pub mod Key;

pub mod New;

pub mod Parse;

pub mod Text;
