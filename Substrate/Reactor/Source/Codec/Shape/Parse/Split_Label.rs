//! # Reactor::Codec::Shape::Parse::Split_Label: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Split_Label` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Split a labeled element `name: Type` or `name?: Type` at its top-level
/// colon; returns `(label, optional, type text)`.
pub(super) fn Fn(Part: &str) -> Option<(&str, bool, &str)> {
	let Colon = Find_Top_Level_Colon(Part)?;

	let mut Label = Part[..Colon].trim();

	let Optional = if let Some(Stripped) = Label.strip_suffix('?') {
		Label = Stripped.trim_end();

		true
	} else {
		false
	};

	if !Is_Identifier(Label) {
		return None;
	}

	Some((Label, Optional, Part[Colon + 1..].trim()))
}


use super::Find_Top_Level_Colon::Fn as Find_Top_Level_Colon;
use super::Is_Identifier::Fn as Is_Identifier;
