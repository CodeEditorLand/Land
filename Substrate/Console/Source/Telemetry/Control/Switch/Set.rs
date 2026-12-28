//! # Telemetry::Control::Switch::Set: Set

/// Turn the pipe on or off for this process. Overrides the environment
/// default (`ConsoleTelemetry=on`), which is how a non-Console Element enables
/// it.
pub fn Fn(On:bool) {

	ENABLED.store(
		match On {
			true => 1,

			false => 0,
		},

		Ordering::Relaxed,
	);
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
