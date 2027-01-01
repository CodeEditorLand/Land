//! # Telemetry::Runtime::Identity::Clock::Next: Next

/// A per-span id: FNV-1a 64-bit (`Hosted::Digest::Fnv64::Value`) over the
/// big-endian process id, wall-clock nanoseconds and process counter.
pub(in crate::Telemetry) fn Fn() -> u64 {

	let mut Material:Vec<u8> = Vec::with_capacity(24);

	Material.extend_from_slice(&u64::from(std::process::id()).to_be_bytes());

	Material.extend_from_slice(&Now().to_be_bytes());

	Material.extend_from_slice(
		&COUNTER.fetch_add(1, Ordering::Relaxed).to_be_bytes(),
	);

	Hosted::Digest::Fnv64::Value::Fn(&Material)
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

use crate::Telemetry::{
	Runtime::Identity::Clock::Now::Fn as Now,
	State::Counters::COUNTER::Const as COUNTER,
};
