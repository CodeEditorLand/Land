//! # Pulse::Plane::Fn: the process-wide capture ring lock
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<Capture::Ring::CaptureRing>` MUST return the shared
//!   ring lock, initialised with capacity 256.
//!
//! ## Limits
//!
//! - Lazily initialised once per process.

pub(crate) fn Fn() -> &'static Mutex<Ring::CaptureRing> {

	super::Static.get_or_init(|| Mutex::new(Ring::New::Fn(256)))
}

use std::sync::Mutex;

use crate::Capture::Ring;
