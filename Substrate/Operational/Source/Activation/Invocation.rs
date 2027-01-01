//! # Operational::Activation::Invocation: one invocation attempt
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<InvocationKind>` row: its
//!   typed fields `Activation` and `Attempt` (starting at one) live in `Body`,
//!   its identity is `invocation/<text>` and its provenance lives in the
//!   `Operational::Activation` origin.
//! - Its constructors and operations live in child modules.
//!
//! ## Limits
//!
//! - A pure value row; no clock or registry.

#[path = "Invocation/Check.rs"]
pub mod Check;

#[path = "Invocation/Digest.rs"]
pub mod Digest;

#[path = "Invocation/New.rs"]
pub mod New;

#[path = "Invocation/Next.rs"]
pub mod Next;

#[path = "Invocation/Parse.rs"]
pub mod Parse;

#[path = "Invocation/Text.rs"]
pub mod Text;

/// Typed body of one invocation Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// The activation being invoked.
	pub Activation: super::super::Lifecycle::Activation::Struct,

	/// The attempt number, starting at one.
	pub Attempt: u32,
}

/// Validates one invocation row body: valid activation and a real attempt.
pub fn Validate_Invocation(Body: &Body) -> Result<(), String> {
	super::super::Lifecycle::Activation::Check::Fn(&Body.Activation)?;

	if Body.Attempt == 0 {
		return Err(String::from("invocation attempt must be at least one"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	InvocationKind,
	"Invocation",
	Body,
	Validate_Invocation
);

/// Canonical invocation Container row alias.
pub type Struct = ::Carrier::Container<InvocationKind>;
