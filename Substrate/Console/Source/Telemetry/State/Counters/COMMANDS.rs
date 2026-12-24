//! # Telemetry::State::Counters::COMMANDS: process counter

use std::sync::atomic::AtomicU64;

pub(in crate::Telemetry) static Const:AtomicU64 = AtomicU64::new(0);
