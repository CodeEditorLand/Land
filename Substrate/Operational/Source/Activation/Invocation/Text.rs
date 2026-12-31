//! # Operational::Activation::Invocation::Text: the invocation's text form
//!
//! ## Contract
//!
//! - `Text(&self) -> String` MUST return the invocation's single-line text
//!   form.
//!
//! ## Limits
//!
//! - Activation text followed by the attempt.

impl super::ActivationInvocation {
	/// The invocation's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}:{}", self.Activation.Text(), self.Attempt)
	}
}
