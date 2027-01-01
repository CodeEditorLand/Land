//! # Operational::Activation::Reason::Parse: parse a reason name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<ActivationReason>` MUST parse the declared
//!   lowercase name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`.

/// Parse the variant from its declared literal.
pub fn Fn(Name:&str) -> Option<super::ActivationReason> {

	match Name {
		"requested" => Some(super::ActivationReason::Requested),

		"cued" => Some(super::ActivationReason::Cued),

		"allowed" => Some(super::ActivationReason::Allowed),

		"blocked" => Some(super::ActivationReason::Blocked),

		"excluded" => Some(super::ActivationReason::Excluded),

		"reused" => Some(super::ActivationReason::Reused),

		_ => None,
	}
}
