//! # Operational::Activation::Reason::Parse: parse a reason name
//!
//! ## Contract
//!
//! - `Parse(<Name>) -> Option<Self>` MUST parse the declared lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

impl super::ActivationReason {
	/// Parse the variant from its declared literal.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"requested" => Some(Self::Requested),

			"cued" => Some(Self::Cued),

			"allowed" => Some(Self::Allowed),

			"blocked" => Some(Self::Blocked),

			"excluded" => Some(Self::Excluded),

			"reused" => Some(Self::Reused),

			_ => None,
		}
	}
}
