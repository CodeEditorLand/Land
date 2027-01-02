//! # Hosted::Platform::Process::Usage::Struct: process or aggregate child usage snapshot
//!
//! ## Contract
//!
//! - `Struct { CPU_Millis, Peak_Memory_Bytes }`: cumulative user plus kernel CPU
//!   time in whole milliseconds and peak resident working set in bytes since
//!   process start; each is `None` when the platform does not expose it.
//!
//! ## Limits
//!
//! - Plain data snapshot only; reading and subtraction live in the sibling leaves.

/// Process or aggregate child usage snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Cumulative user plus kernel CPU time in whole milliseconds, when the
	/// platform exposes it.
	pub CPU_Millis: Option<u64>,

	/// Peak resident working set in bytes since process start, when the
	/// platform exposes it.
	pub Peak_Memory_Bytes: Option<u64>,
}
