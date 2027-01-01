//! # TestSupport::Serial: serialize environment-mutating tests in one binary
//!
//! ## Contract
//!
//! - `Fn() -> MutexGuard<'static, ()>`: acquires the one process-wide test
//!   serialization mutex for the current test binary, recovering from a
//!   poisoned lock.
//!
//! ## Limits
//!
//! - Serializes tests within one test binary; separate test binaries are
//!   separate processes and do not share the lock.

static SERIAL: Mutex<()> = Mutex::new(());

/// Acquire the one serialization mutex for environment-mutating tests.
pub fn Fn() -> MutexGuard<'static, ()> {

	SERIAL.lock().unwrap_or_else(|Each| Each.into_inner())
}

use std::sync::{Mutex, MutexGuard};
