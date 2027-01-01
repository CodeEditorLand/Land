//! # Operational::Activation::Receipt: evidence for one invocation
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<ReceiptKind>` row: its typed
//!   fields `Invocation`, `Outcome` and `Evidence` live in `Body`, its identity
//!   is `receipt/<text>` and its provenance lives in the
//!   `Operational::Activation` origin.
//! - Its constructors and operations live in child modules.
//!
//! ## Limits
//!
//! - A pure value row; no clock or registry.

#[path = "Receipt/Check.rs"]
pub mod Check;

#[path = "Receipt/Digest.rs"]
pub mod Digest;

#[path = "Receipt/New.rs"]
pub mod New;

#[path = "Receipt/Parse.rs"]
pub mod Parse;

#[path = "Receipt/Passed.rs"]
pub mod Passed;

#[path = "Receipt/Text.rs"]
pub mod Text;

/// Typed body of one receipt Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The invocation that produced this receipt.
	pub Invocation: super::Invocation::Struct,

	/// What happened.
	pub Outcome: super::Outcome::ActivationOutcomeEnum,

	/// A stable evidence/digest string.
	pub Evidence: String,
}

/// Validates one receipt row body: valid attempt and named single-line
/// evidence.
pub fn Validate_Receipt(Body: &Body) -> Result<(), String> {
	super::Invocation::Check::Fn(&Body.Invocation)?;

	let Cue_Name = &Body.Invocation.Body.Activation.Body.Cue.Body.Name;

	if Body.Evidence.is_empty() {
		return Err(format!("receipt for `{Cue_Name}` has no evidence"));
	}

	if !Evidential::Field::Single_Line::Fn(&Body.Evidence) {
		return Err(format!(
			"receipt for `{Cue_Name}` has evidence with a tab, newline or \
			 carriage return"
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ReceiptKind,
	"Receipt",
	Body,
	Validate_Receipt
);

/// Canonical receipt Container row alias.
pub type Struct = ::Carrier::Container<ReceiptKind>;
