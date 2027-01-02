//! # Hosted::ExtensionCompatibility::Range::Parse::Parse_Range_Host: parse one host version for the npm range matcher

pub(in crate::ExtensionCompatibility::Range) fn Fn(
	Text: &str,
) -> Option<Range_Version> {
	let Parts = Range_Components(Text)?;

	Some(Range_Version {
		Major: Parts.first().copied().flatten()?,

		Minor: Parts.get(1).copied().flatten().unwrap_or(0),

		Patch: Parts.get(2).copied().flatten().unwrap_or(0),
	})
}

use super::{
	Range_Components::Fn as Range_Components,
	Range_Version::Struct as Range_Version,
};
