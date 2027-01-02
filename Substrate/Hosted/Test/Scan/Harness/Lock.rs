//! # Hosted::Test::Scan::Harness::Lock: serialize Scan tests and reset scan cache
//! state
//!
//! ## Contract
//!
//! - `Fn() -> MutexGuard<'static, ()>` MUST acquire the per-binary
//!   serialization mutex through `TestSupport::Serial::Fn`, unbind and clear
//!   the process scan cache, reset scan metrics, and return the guard while
//!   poisoned locks recover.
//!
//! ## Limits
//!
//! - Serializes Scan tests within this test binary only; separate test binaries
//!   are separate processes and do not share the lock.

/// Acquire the shared serialization mutex and reset the process scan cache
/// before a test body.
pub fn Fn() -> std::sync::MutexGuard<'static, ()> {
	let Guard = TestSupport::Serial::Fn();

	Scan::Cache::Unbind();

	Scan::Cache::Clear();

	Scan::Metrics::Reset();

	Guard
}

use Hosted::Scan;
