//! # Telemetry::State::Control::ENABLED: the process-wide enable flag

pub(in crate::Telemetry) static Const: AtomicI8 = AtomicI8::new(-1);

use std::sync::atomic::AtomicI8;
