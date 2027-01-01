//! # Operational::Activation::Invocation::Text: the invocation's text form
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String` MUST return the invocation's single-line text
//!   form.
//!
//! ## Limits
//!
//! - Activation text followed by the attempt.

/// The invocation's single-line text form.
pub fn Fn(Invocation: &super::Struct) -> String {
	format!(
		"{}:{}",
		super::super::super::Lifecycle::Activation::Text::Fn(
			&Invocation.Body.Activation
		),
		Invocation.Body.Attempt
	)
}
