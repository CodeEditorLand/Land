//! # Composite::Foundation::Native::Contract::Clock: Clock

/// A clock supplied by the host.
pub trait ContractClock {

	/// Current tick in caller-defined units.
	fn Now(&self) -> u64;
}
