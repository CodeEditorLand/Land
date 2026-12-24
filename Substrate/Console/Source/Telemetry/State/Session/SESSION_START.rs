//! # Telemetry::State::Session::SESSION_START: process session cache

use std::sync::OnceLock;

pub(in crate::Telemetry) static Const:OnceLock<u64> = OnceLock::new();
