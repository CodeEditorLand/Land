//! # Reactor::Codec::Shape::Parse::Strip_Keyword: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Strip_Keyword` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Strip `Keyword` when it is a whole word followed by whitespace.
pub(super) fn Fn<'a>(Text: &'a str, Keyword: &str) -> Option<&'a str> {
	let Rest = Text.strip_prefix(Keyword)?;

	if !Rest.chars().next()?.is_whitespace() {
		return None;
	}

	Some(Rest.trim_start())
}
