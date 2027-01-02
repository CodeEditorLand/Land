//! # Hosted::ExtensionCompatibility::Range::Parse::Range_Version: a parsed three-component version used by the npm range matcher

/// A parsed three-component version used by the npm range matcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::ExtensionCompatibility::Range) struct Struct {
	pub(in crate::ExtensionCompatibility::Range) Major: u64,

	pub(in crate::ExtensionCompatibility::Range) Minor: u64,

	pub(in crate::ExtensionCompatibility::Range) Patch: u64,
}
