//! # Operational::Activation::Invocation::Parse: parse an invocation
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Option<Struct>` MUST parse an invocation from its
//!   single-line text form.
//!
//! ## Limits
//!
//! - Refuses a non-numeric attempt or an invalid invocation.

/// Parse an invocation from its single-line text form.
pub fn Fn(Text:&str) -> Option<super::Struct> {

	let (Activation_Text, Attempt_Text) = Text.rsplit_once(':')?;

	let Attempt = Attempt_Text.parse::<u32>().ok()?;

	let Activation =
		super::super::super::Lifecycle::Activation::Parse::Fn(Activation_Text)?;

	let mut Out = super::New::Fn(Activation);

	Out.Body.Attempt = Attempt;

	let Out_Text = super::Text::Fn(&Out);

	Out.NoticeID = format!("invocation/{Out_Text}");

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
