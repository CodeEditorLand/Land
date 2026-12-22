//! # Composite::Native: M1 native interfaces: clock, environment and storage
//!
//! ## Contract
//!
//! - `Clock`, `Environment` and `Storage` are host-supplied traits;
//!   `Fixed_Clock` and `Empty_Environment` are deterministic test doubles.
//!
//! ## Limits
//!
//! - Traits only; no host implementation lives here.

/// A clock supplied by the host.
pub trait Clock {

	/// Current tick in caller-defined units.
	fn Now(&self) -> u64;
}

/// An environment supplied by the host.
pub trait Environment {

	/// Read one environment value.
	fn Get(&self, Key:&str) -> Option<String>;
}

/// Storage supplied by the host.
pub trait Storage {

	/// Read one path.
	fn Read(&self, Path:&str) -> Result<Vec<u8>, String>;

	/// Write one path.
	fn Write(&self, Path:&str, Bytes:&[u8]) -> Result<(), String>;
}

/// A fixed clock for deterministic tests.
pub struct Fixed_Clock(pub u64);

impl Clock for Fixed_Clock {

	fn Now(&self) -> u64 { self.0 }
}

/// An empty environment.
pub struct Empty_Environment;

impl Environment for Empty_Environment {

	fn Get(&self, _Key:&str) -> Option<String> { None }
}
