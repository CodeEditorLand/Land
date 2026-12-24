//! # Telemetry::State::Control::ENDPOINT: the mutable collector endpoint

use std::sync::{Mutex, OnceLock};

pub(in crate::Telemetry) static Const:OnceLock<Mutex<String>> = OnceLock::new();
