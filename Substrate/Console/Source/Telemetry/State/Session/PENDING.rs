//! # Telemetry::State::Session::PENDING: queued export job handles

use std::sync::{Mutex, OnceLock};

pub(in crate::Telemetry) static Const:OnceLock<Mutex<Vec<std::thread::JoinHandle<()>>>> =
	OnceLock::new();
