//! # Operational::Activation::Invocation::Parse: parse an invocation
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Option<Self>` MUST parse an invocation from its
//!   single-line text form.
//!
//! ## Limits
//!
//! - Refuses a non-numeric attempt or an invalid invocation.

impl super::ActivationInvocation {
	/// Parse an invocation from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Activation_Text, Attempt_Text) = Text.rsplit_once(':')?;

		let Attempt = Attempt_Text.parse::<u32>().ok()?;

		let Out = Self {
			Activation:
				super::super::super::Lifecycle::Activation::ActivationActivation::Parse(
					Activation_Text,
				)?,

			Attempt,
		};

		Out.Check().ok()?;

		Some(Out)
	}
}
