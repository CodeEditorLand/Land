//! # Operational::Activation::Guard::Parse: parse a guard
//!
//! ## Contract
//!
//! - `Parse(<Text>) -> Option<Self>` MUST parse a guard from its single-line
//!   text form.
//!
//! ## Limits
//!
//! - Refuses a non-boolean allow flag or an invalid guard.

impl super::ActivationGuard {
	/// Parse a guard from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Name, Allow) = Text.rsplit_once(':')?;

		let Allow = match Allow {
			"true" => true,

			"false" => false,

			_ => return None,
		};

		let Out = Self::New(Name, Allow);

		Out.Check().ok()?;

		Some(Out)
	}
}
