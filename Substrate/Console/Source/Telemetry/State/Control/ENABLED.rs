//! # Telemetry::State::Control::ENABLED: the process-wide enable flag

use std::sync::atomic::AtomicI8;

pub(in crate::Telemetry) static Const:AtomicI8 = AtomicI8::new(-1);
