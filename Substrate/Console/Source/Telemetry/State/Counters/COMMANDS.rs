//! # Telemetry::State::Counters::COMMANDS: process counter

pub(in crate::Telemetry) static Const: AtomicU64 = AtomicU64::new(0);

use std::sync::atomic::AtomicU64;
