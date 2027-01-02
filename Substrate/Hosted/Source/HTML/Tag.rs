//! # Hosted::HTML::Elements::Tag: render one element
//!
//! ## Contract
//!
//! - `Fn(<Tag>, <Attrs>, <Children>) -> String`: renders one element with
//!   ordered attributes and raw child markup.
//!
//! ## Limits
//!
//! - Elements always close explicitly; no markup parsing or validation is
//!   performed.

/// Renders one element with ordered attributes and raw child markup.
pub fn Fn(
	Tag: &str,

	Attrs: &[super::Attribute::HTMLAttribute],

	Children: &str,
) -> String {
	let mut Out = String::new();

	Out.push('<');

	Out.push_str(Tag);

	for Each in Attrs {
		Out.push(' ');

		Out.push_str(&Each.Name);

		Out.push_str("=\"");

		Out.push_str(&Each.Value);

		Out.push('"');
	}

	Out.push('>');

	Out.push_str(Children);

	Out.push_str("</");

	Out.push_str(Tag);

	Out.push('>');

	Out
}
