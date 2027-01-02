//! # Hosted::HTML::Elements::Attr: escaped attribute
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Value>) -> Attribute::HTMLAttribute`: an attribute whose
//!   value is escaped through `Escape::HTML`.
//!
//! ## Limits
//!
//! - Escapes only through `Escape::HTML`; no validation of the name.

/// An attribute whose value is escaped through `Escape::HTML`.
pub fn Fn(Name: &str, Value: &str) -> super::Attribute::HTMLAttribute {
	super::Attribute::HTMLAttribute {
		Name: Name.to_string(),

		Value: crate::Escape::HTML::Fn(Value),
	}
}
