//! # Composite::Foundation::Native::Contract::Environment: Environment

/// An environment supplied by the host.
pub trait Trait {

	/// Read one environment value.
	fn Get(&self, Key:&str) -> Option<String>;
}
