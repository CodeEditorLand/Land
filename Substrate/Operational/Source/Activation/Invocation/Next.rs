//! # Operational::Activation::Invocation::Next: the next attempt
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Struct` MUST return the next invocation attempt row,
//!   saturating at the maximum attempt.
//!
//! ## Limits
//!
//! - Clones the activation row and re-derives the invocation identity.

/// The next invocation attempt row, saturating at the maximum attempt.
pub fn Fn(Invocation: &super::Struct) -> super::Struct {
	let mut Out = Invocation.clone();

	Out.Body.Attempt = Invocation.Body.Attempt.saturating_add(1);

	let Text = super::Text::Fn(&Out);

	Out.NoticeID = format!("invocation/{Text}");

	Out
}
