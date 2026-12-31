//! # Operational::Activation::Machine::Name: the machine's lowercase name
//!
//! ## Contract
//!
//! - `Name(&self) -> &'static str` MUST return the declared lowercase name.
//!
//! ## Limits
//!
//! - One literal per variant.

impl super::ActivationMachine {
	/// The variant's declared literal.
	pub fn Name(&self) -> &'static str {
		match self {
			Self::Build => "build",

			Self::Runtime => "runtime",

			Self::Dev => "dev",

			Self::Recovery => "recovery",
		}
	}
}
