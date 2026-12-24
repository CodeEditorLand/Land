//! # Telemetry::Runtime::Identity::Trace: Trace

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

use crate::Telemetry::State::Session::TRACE::Const as TRACE;
use crate::Telemetry::Runtime::Identity::Clock::Next::Fn as Next;

/// The process-wide trace id for one Console session.
pub(in crate::Telemetry) fn Fn() -> &'static str {
	TRACE.get_or_init(|| {
		format!("{:032x}", ((Next() as u128) << 64) | (Next() as u128))
	})
}
