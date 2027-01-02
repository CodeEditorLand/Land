//! # Hosted::ExtensionCompatibility::Range::Parse::Range_Version: a parsed three-component version used by the npm range matcher

/// A parsed three-component version used by the npm range matcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Struct {
	pub(super) Major: u64,

	pub(super) Minor: u64,

	pub(super) Patch: u64,
}
