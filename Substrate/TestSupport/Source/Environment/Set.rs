//! # TestSupport::Environment::Set: set or unset one environment variable
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Value>) -> Guard`: sets `<Name>` to `<Value>` or removes it
//!   when `None`, restoring the previous value when the guard drops.
//!
//! ## Limits
//!
//! - Mutates the process environment; callers serialize with
//!   `TestSupport::Serial::Fn`.

/// Set `<Name>` to `<Value>` (or remove it when `None`), restoring the previous
/// value on drop.
pub fn Fn(Name:&'static str, Value:Option<&str>) -> Guard {

	let Saved = std::env::var_os(Name);

	// SAFETY: callers serialize environment-mutating tests and Drop restores the
	// previous value before the next test runs.
	unsafe {
		match Value {
			Some(Value) => std::env::set_var(Name, Value),

			None => std::env::remove_var(Name),
		}
	}

	Guard { Name, Saved }
}

impl Drop for Guard {

	fn drop(&mut self) {
		// SAFETY: see Fn.
		unsafe {
			match &self.Saved {
				Some(Value) => std::env::set_var(self.Name, Value),

				None => std::env::remove_var(self.Name),
			}
		}
	}
}

use super::Guard;
