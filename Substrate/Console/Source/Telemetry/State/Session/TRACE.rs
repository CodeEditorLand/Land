//! # Telemetry::State::Session::TRACE: process session cache

pub(in crate::Telemetry) static Const: OnceLock<String> = OnceLock::new();

use std::sync::OnceLock;
