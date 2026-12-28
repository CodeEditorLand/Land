//! # Operational::Activation::Receipt: evidence for one invocation
//!
//! ## Contract
//!
//! - `Struct` MUST carry the invocation that produced it, what happened
//!   (`Outcome::Enum`) and a stable evidence string.
//!
//! ## Limits
//!
//! - A plain value; its constructors and operations live in child modules.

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

/// Authoritative evidence for one invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The invocation that produced this receipt.
	pub Invocation:super::Invocation::Struct,

	/// What happened.
	pub Outcome:super::Outcome::Enum,

	/// A stable evidence/digest string.
	pub Evidence:String,
}
