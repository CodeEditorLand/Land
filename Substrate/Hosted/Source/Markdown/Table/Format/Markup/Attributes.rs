//! # Hosted::Markdown::Table::Format::Markup::Attributes: element attributes
//!
//! ## Contract
//!
//! - `Fn(<Attrs>) -> String`: one element's attributes, every value quoted, in
//!   source order.
//!
//! ## Limits
//!
//! - Delegates to `Markdown::Inline::Attributes::Fn`.

/// One element's attributes, every value quoted, in source order.
pub(in crate::Markdown::Table::Format) fn Fn(
	Attrs: &[(String, String)],
) -> String {
	crate::Markdown::Inline::Attributes::Fn(Attrs)
}
