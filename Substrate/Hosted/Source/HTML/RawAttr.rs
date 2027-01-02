//! # Hosted::HTML::Elements::RawAttr: raw attribute
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Value>) -> Attribute::HTMLAttribute`: an attribute whose
//!   value is already safe markup.
//!
//! ## Limits
//!
//! - Performs no escaping; the caller guarantees the value is safe.

/// An attribute whose value is already safe markup.
pub fn Fn(Name: &str, Value: &str) -> super::Attribute::HTMLAttribute {
	super::Attribute::HTMLAttribute {
		Name: Name.to_string(),

		Value: Value.to_string(),
	}
}
