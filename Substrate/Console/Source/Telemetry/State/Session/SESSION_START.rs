//! # Telemetry::State::Session::SESSION_START: process session cache

pub(in crate::Telemetry) static Const: OnceLock<u64> = OnceLock::new();

use std::sync::OnceLock;
