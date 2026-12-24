//! # Telemetry::Runtime::Session::Begin: Begin

/// Open the session: remember when the Console started and mint the root span
/// id.
pub fn Fn() {
	let _ = SESSION_START.set(Now());

	let _ = SESSION.get_or_init(|| format!("{:016x}", Next()));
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

use crate::Telemetry::State::Session::SESSION::Const as SESSION;
use crate::Telemetry::State::Session::SESSION_START::Const as SESSION_START;
use crate::Telemetry::Runtime::Identity::Clock::Next::Fn as Next;
use crate::Telemetry::Runtime::Identity::Clock::Now::Fn as Now;
