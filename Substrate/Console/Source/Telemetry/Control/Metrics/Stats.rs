//! # Telemetry::Control::Metrics::Stats: Stats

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

use crate::Telemetry::State::Counters::SENT::Const as SENT;
use crate::Telemetry::State::Counters::FAILED::Const as FAILED;

/// `(sent, failed)` raw HTTP posts since start.
pub fn Fn() -> (u64, u64) {
	(SENT.load(Ordering::Relaxed), FAILED.load(Ordering::Relaxed))
}
