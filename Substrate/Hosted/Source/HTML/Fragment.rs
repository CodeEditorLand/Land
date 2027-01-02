//! # Hosted::HTML::Elements::Fragment: concatenate child markup
//!
//! ## Contract
//!
//! - `Fn(<Children>) -> String`: concatenates child markup in order.
//!
//! ## Limits
//!
//! - No wrapping element and no validation.

/// Concatenates child markup in order.
pub fn Fn(Children: &[String]) -> String { Children.concat() }
