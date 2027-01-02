//! # Hosted::Test::StageCache::Harness::EnvironmentRestore: restore one
//! environment value when the guard drops
//!
//! ## Contract
//!
//! - `Struct` holds the observed `Name` and `Saved` value; dropping it MUST
//!   restore the observed value through `std::env::set_var` or remove the
//!   variable when none was observed.

/// Environment guard that restores the observed value when dropped.
pub struct Struct {
	pub Name: &'static str,

	pub Saved: Option<std::ffi::OsString>,
}

impl Drop for Struct {
	fn drop(&mut self) {
		// SAFETY: callers hold Serial_Guard and restore the observed value.
		unsafe {
			match &self.Saved {
				Some(Value) => std::env::set_var(self.Name, Value.as_os_str()),

				None => std::env::remove_var(self.Name),
			}
		}
	}
}
