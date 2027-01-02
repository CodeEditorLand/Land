//! # Operational::Activation::Reason::Parse: parse a reason name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<ActivationReason>` MUST parse the declared lowercase
//!   name.
//!
//! ## Limits
//!
//! - An unknown name yields `None`; derived from `ActivationReason::From_Str`.

/// Parse the variant from its declared literal.
pub fn Fn(Name: &str) -> Option<super::ActivationReason> {
	super::ActivationReason::From_Str(Name)
}
