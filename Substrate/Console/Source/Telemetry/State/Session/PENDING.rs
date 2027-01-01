//! # Telemetry::State::Session::PENDING: queued export job handles

pub(in crate::Telemetry) static Const: OnceLock<
	Mutex<Vec<std::thread::JoinHandle<()>>>,
> = OnceLock::new();

use std::sync::{Mutex, OnceLock};
