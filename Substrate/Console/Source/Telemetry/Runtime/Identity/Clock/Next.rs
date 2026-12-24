//! # Telemetry::Runtime::Identity::Clock::Next: Next

/// A per-span id.
pub(in crate::Telemetry) fn Fn() -> u64 {
	let mut Hasher = DefaultHasher::new();

	std::process::id().hash(&mut Hasher);

	Now().hash(&mut Hasher);

	COUNTER.fetch_add(1, Ordering::Relaxed).hash(&mut Hasher);

	Hasher.finish()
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

use crate::Telemetry::State::Counters::COUNTER::Const as COUNTER;
use crate::Telemetry::Runtime::Identity::Clock::Now::Fn as Now;
