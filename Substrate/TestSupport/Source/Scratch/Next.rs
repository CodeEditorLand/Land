//! # TestSupport::Scratch::Next: monotonic suffix for unique scratch names
//!
//! ## Contract
//!
//! - `Fn() -> usize`: returns the next process-local monotonic suffix, starting
//!   at zero.
//!
//! ## Limits
//!
//! - Process-local only; two processes may return the same suffix.

/// Return the next process-local monotonic scratch suffix.
pub fn Fn() -> usize {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	NEXT.fetch_add(1, Ordering::Relaxed)
}

use std::sync::atomic::{AtomicUsize, Ordering};
