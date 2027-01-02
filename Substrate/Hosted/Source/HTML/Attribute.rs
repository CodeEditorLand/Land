//! # Hosted::HTML::Elements::Attribute: one ordered element attribute
//!
//! ## Contract
//!
//! - `HTMLAttribute`: one ordered element attribute with a name and an escaped
//!   or trusted raw value.
//!
//! ## Limits
//!
//! - A plain data shape; escaping is the caller's choice through `Attr` or
//!   `RawAttr`.

/// One ordered element attribute.
pub struct HTMLAttribute {
	/// Attribute name.
	pub Name: String,

	/// Attribute value, already escaped or trusted raw markup.
	pub Value: String,
}
