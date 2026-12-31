//! # Operational::Activation::Invocation: one invocation attempt
//!
//! ## Contract
//!
//! - `Struct` MUST carry the activation being invoked and the attempt number,
//!   starting at one.
//!
//! ## Limits
//!
//! - A plain value; its constructors and operations live in child modules.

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

/// One invocation attempt of an activation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivationInvocation {
	/// The activation being invoked.
	pub Activation:super::super::Lifecycle::Activation::ActivationActivation,

	/// The attempt number, starting at one.
	pub Attempt:u32,
}
