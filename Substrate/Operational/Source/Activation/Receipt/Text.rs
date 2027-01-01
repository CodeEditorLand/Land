//! # Operational::Activation::Receipt::Text: the receipt's canonical text
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String` MUST return the receipt's canonical text that
//!   the digest covers.
//!
//! ## Limits
//!
//! - Invocation text, outcome name and evidence.

/// The receipt's canonical text that the digest covers.
pub fn Fn(Receipt:&super::Struct) -> String {

	format!(
		"{}:{}:{}",

		super::super::Invocation::Text::Fn(&Receipt.Body.Invocation),

		super::super::Outcome::Name::Fn(&Receipt.Body.Outcome),

		Receipt.Body.Evidence
	)
}
