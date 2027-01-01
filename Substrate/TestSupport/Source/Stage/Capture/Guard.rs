//! # TestSupport::Stage::Capture::Guard: install the stage record sink
//!
//! ## Contract
//!
//! - `Install() -> Guard`: installs the capturing sink and returns a guard that
//!   restores the previous sink when it drops.
//!
//! ## Limits
//!
//! - Process-wide sink state; callers serialize with `TestSupport::Serial::Fn`.

/// A captured stage sink that restores the previous sink on drop.
pub struct Guard {
	Previous: Option<Sink>,
}

impl Guard {
	/// Install the capturing sink and return a guard restoring the previous
	/// sink.
	pub fn Install() -> Self {
		let Previous = Current_Sink();

		Set_Sink(Some(super::Capture));

		Guard { Previous }
	}
}

impl Drop for Guard {
	fn drop(&mut self) { Set_Sink(self.Previous); }
}

/// Install the capturing sink and return a guard restoring the previous sink.
///
/// Module-level entry point for
/// `TestSupport::Stage::Capture::Guard::Install()`.
pub fn Install() -> Guard { Guard::Install() }

use Hosted::Stage::{Current_Sink, Set_Sink, Sink};
