//! # Operational::Activation::Receipt::Text: the receipt's canonical text
//!
//! ## Contract
//!
//! - `Text(&self) -> String` MUST return the receipt's canonical text that the
//!   digest covers.
//!
//! ## Limits
//!
//! - Invocation text, outcome name and evidence.

impl super::ActivationReceipt {
	/// The receipt's canonical text that the digest covers.
	pub fn Text(&self) -> String {
		format!(
			"{}:{}:{}",
			self.Invocation.Text(),
			self.Outcome.Name(),
			self.Evidence
		)
	}
}
