//! # Operational::Activation::Cue::Text: the cue's text form
//!
//! ## Contract
//!
//! - `Text(&self) -> String` MUST return the cue's single-line text form.
//!
//! ## Limits
//!
//! - `Name:Machine`.

impl super::Struct {

	/// The cue's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}:{}", self.Name, self.Machine.Name())
	}
}
