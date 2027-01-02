//! # Hosted::HTML::Elements::Class: raw class attribute
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> Attribute::HTMLAttribute`: a raw `class` attribute.
//!
//! ## Limits
//!
//! - Performs no escaping; the caller guarantees the value is safe.

/// A raw `class` attribute.
pub fn Fn(Value: &str) -> super::Attribute::HTMLAttribute {
	super::RawAttr::Fn("class", Value)
}
