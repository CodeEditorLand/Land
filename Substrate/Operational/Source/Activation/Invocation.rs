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

pub mod Check;

pub mod Digest;

pub mod New;

pub mod Next;

pub mod Parse;

pub mod Text;

/// One invocation attempt of an activation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The activation being invoked.
	pub Activation:super::super::Lifecycle::Activation::Struct,

	/// The attempt number, starting at one.
	pub Attempt:u32,
}
