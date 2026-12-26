//! # Telemetry::Control::Switch::Enabled: Enabled

/// Whether the pipe is currently emitting.
pub fn Fn() -> bool {

	match ENABLED.load(Ordering::Relaxed) {
		1 => true,

		0 => false,

		_ => {
			match R!(std::env::var("ConsoleTelemetry") |> Ok).as_deref() {
				Some("on") | Some("true") | Some("1") => true,

				_ => false,
			}
		},
	}
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	io::{Read, Write},
	net::{SocketAddr, TcpStream, ToSocketAddrs},
	sync::{
		Mutex,
		OnceLock,
		atomic::{AtomicI8, AtomicU64, Ordering},
		mpsc,
	},
	time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::Telemetry::State::Control::ENABLED::Const as ENABLED;
