//! # Hosted::Markdown::Inline::Attributes: element attributes
//!
//! ## Contract
//!
//! - `Fn(<Attrs>) -> String`: every attribute as ` key="value"`.
//! - `MUST` emit attributes in source order (mechanism: iterator order).
//!
//! ## Limits
//!
//! - Does not escape values; a quote in a value is emitted verbatim.

/// Renders one element's attributes, every value quoted, in source order.
pub fn Fn(Attrs: &[(String, String)]) -> String {
	{
		let Eliminated: Vec<String> = Attrs
			.iter()
			.map(|(Key, Value)| format!(" {Key}=\"{Value}\""))
			.collect();

		Eliminated
	}
	.join("")
}
