//! # Operational::Activation::Guard::Text: the guard's text form
//!
//! ## Contract
//!
//! - `Text(&self) -> String` MUST return the guard's single-line text form.
//!
//! ## Limits
//!
//! - `Name:Allow`.

impl super::ActivationGuard {
	/// The guard's single-line text form.
	pub fn Text(&self) -> String { format!("{}:{}", self.Name, self.Allow) }
}
