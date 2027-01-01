//! # Hosted::Markdown::Inline::Tag: one opening or self-closing tag
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Attrs>, <SelfClosing>) -> String`: one opening tag, or a
//!   self-closing tag when `<SelfClosing>` is set.
//! - `MUST` render attributes through `Attributes::Fn` (mechanism:
//!   `Attributes::Fn`).
//!
//! ## Limits
//!
//! - Emits no closing tag.
//! - Does not escape the name or attribute values.

/// Renders one opening tag or self-closing tag.
pub fn Fn(Name: &str, Attrs: &[(String, String)], SelfClosing: bool) -> String {
	match SelfClosing {
		true => format!("<{Name}{} />", super::Attributes::Fn(Attrs)),

		false => format!("<{Name}{}>", super::Attributes::Fn(Attrs)),
	}
}
