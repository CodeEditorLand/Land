//! # Telemetry::State::Control::ENDPOINT: the mutable collector endpoint

pub(in crate::Telemetry) static Const: OnceLock<Mutex<String>> =
	OnceLock::new();

use std::sync::{Mutex, OnceLock};
