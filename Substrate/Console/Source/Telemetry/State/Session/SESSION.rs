//! # Telemetry::State::Session::SESSION: process session cache

use std::sync::OnceLock;

pub(in crate::Telemetry) static Const:OnceLock<String> = OnceLock::new();
