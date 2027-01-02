//! # Hosted::Platform::Process::Supervisor::Runtime::Start_Error: why Start did not return a running child handle

/// Why `Start` did not return a running child handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The program could not be spawned; `Message` is the OS error text.
	Spawn {
		/// Program text as requested.
		Program: String,

		/// Operating-system error text.
		Message: String,
	},

	/// A previous generation of this name is still being stopped.
	Stopping {
		/// Stable child identity.
		Name: String,
	},

	/// The attempt ended before it could report a spawn.
	Unavailable {
		/// Failure text.
		Message: String,
	},
}

pub mod Display;

pub mod Error;
