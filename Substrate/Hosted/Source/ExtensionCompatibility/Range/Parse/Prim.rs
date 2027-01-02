//! # Hosted::ExtensionCompatibility::Range::Parse::Prim: one primitive comparison an npm range expands into

/// One primitive comparison an npm range expands into.
#[derive(Clone, Copy, Debug)]
pub(in crate::ExtensionCompatibility::Range) enum Enum {
	Ge(Range_Version),

	Gt(Range_Version),

	Le(Range_Version),

	Lt(Range_Version),

	Eq(Range_Version),
}

use super::Range_Version::Struct as Range_Version;
