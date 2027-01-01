//! # Operational::Activation::Activation: one activation
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<ActivationKind>` row: its
//!   typed fields `Cue`, `Guard`, `State` and `Reason` live in `Body`, its
//!   identity is `activation/<text>` and its provenance lives in the
//!   `Operational::Activation` origin.
//! - `New`, `New_With`, `Check`, `Digest`, `Is_Active`, `Parse`, `Text` and
//!   `Transition` live in child modules.
//!
//! ## Limits
//!
//! - A pure value row; no clock or registry.

#[path = "Activation/Check.rs"]
pub mod Check;

#[path = "Activation/Digest.rs"]
pub mod Digest;

#[path = "Activation/Is_Active.rs"]
pub mod Is_Active;

#[path = "Activation/New.rs"]
pub mod New;

#[path = "Activation/New_With.rs"]
pub mod New_With;

#[path = "Activation/Parse.rs"]
pub mod Parse;

#[path = "Activation/Text.rs"]
pub mod Text;

#[path = "Activation/Transition.rs"]
pub mod Transition;

/// Typed body of one activation Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The cue that selected the cell.
	pub Cue: super::Cue::Struct,

	/// The guard that allowed or blocked it.
	pub Guard: super::Guard::Struct,

	/// The current state.
	pub State: super::State::ActivationStateEnum,

	/// Why the activation is in this state.
	pub Reason: super::Reason::ActivationReason,
}

/// Validates one activation row body: cue, guard, state and reason agree.
pub fn Validate_Activation(Body: &Body) -> Result<(), String> {
	super::Cue::Check::Fn(&Body.Cue)?;

	super::Guard::Check::Fn(&Body.Guard)?;

	if Body.State == super::State::ActivationStateEnum::Idle
		&& Body.Reason == super::Reason::ActivationReason::Allowed
	{
		return Err(format!(
			"activation `{}` is idle but claims to be allowed",
			Body.Cue.Body.Name
		));
	}

	if Body.State == super::State::ActivationStateEnum::Ready
		&& Body.Reason == super::Reason::ActivationReason::Blocked
	{
		return Err(format!(
			"activation `{}` is ready but claims to be blocked",
			Body.Cue.Body.Name
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ActivationKind,
	"Activation",
	Body,
	Validate_Activation
);

/// Canonical activation Container row alias.
pub type Struct = ::Carrier::Container<ActivationKind>;
