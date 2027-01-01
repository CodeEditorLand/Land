//! # Operational::Activation::Guard::Parse: parse a guard
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<Struct>` MUST parse a guard from its single-line
//!   text form.
//!
//! ## Limits
//!
//! - Refuses a non-boolean allow flag or an invalid guard.

/// Parse a guard from its single-line text form.
pub fn Fn(Text: &str) -> Option<super::Struct> {
	let (Name, Allow) = Text.rsplit_once(':')?;

	let Allow = match Allow {
		"true" => true,

		"false" => false,

		_ => return None,
	};

	let Out = super::New::Fn(Name, Allow);

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
