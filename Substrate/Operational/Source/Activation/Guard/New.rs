//! # Operational::Activation::Guard::New: build a guard decision
//!
//! ## Contract
//!
//! - `New(<Name>, <Allow>) -> Self` MUST build a guard decision.
//!
//! ## Limits
//!
//! - Copies the name into an owned `String`.

impl super::ActivationGuard {
	/// Build a guard decision.
	pub fn New(Name:&str, Allow:bool) -> Self {
		Self { Allow, Name:Name.to_string() }
	}
}
