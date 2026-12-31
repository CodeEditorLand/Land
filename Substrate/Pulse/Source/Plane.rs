//! # Pulse::Plane: the process-wide capture ring
//!
//! ## Contract
//!
//! - `Static` MUST hold the one process-wide ring, built with capacity 256.
//! - `Fn::Fn()` MUST return the shared ring lock.
//!
//! ## Limits
//!
//! - In-process only; the ring is created on first use.

static Static: OnceLock<Mutex<Ring::CaptureRing>> = OnceLock::new();

pub mod Fn;

use std::sync::{Mutex, OnceLock};

use crate::Capture::Ring;
