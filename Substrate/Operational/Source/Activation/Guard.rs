//! # Operational::Activation::Guard: a condition that must allow activation
//!
//! ## Contract
//!
//! - `Struct` MUST carry the guard name and whether the guard allows the
//!   activation.
//!
//! ## Limits
//!
//! - A plain value; `New`, `Check`, `Text` and `Parse` live in child modules.

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;

/// A condition that must allow activation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The guard name.
	pub Name:String,

	/// Whether the guard allows the activation.
	pub Allow:bool,
}
