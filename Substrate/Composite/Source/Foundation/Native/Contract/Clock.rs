//! # Composite::Foundation::Native::Contract::Clock: Clock

/// A clock supplied by the host.
pub trait Trait {

	/// Current tick in caller-defined units.
	fn Now(&self) -> u64;
}
