//! # Operational::Activation::Activation::Text: the activation's text form
//!
//! ## Contract
//!
//! - `Text(&self) -> String` MUST return the activation's single-line text
//!   form.
//!
//! ## Limits
//!
//! - Six colon-separated fields.

impl super::ActivationActivation {
	/// The activation's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}:{}:{}:{}:{}:{}",
			self.Cue.Name,
			self.Cue.Machine.Name(),
			self.Guard.Name,
			self.Guard.Allow,
			self.State.Name(),
			self.Reason.Name()
		)
	}
}
