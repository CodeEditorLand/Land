//! # Telemetry::Runtime::Identity::Session: Session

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
use crate::Telemetry::Runtime::Identity::Clock::Next::Fn as Next;

/// The root span id every command span hangs under.
pub(in crate::Telemetry) fn Fn() -> &'static str {
	SESSION.get_or_init(|| format!("{:016x}", Next()))
}
