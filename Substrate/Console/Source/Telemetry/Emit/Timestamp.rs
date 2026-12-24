//! # Telemetry::Emit::Timestamp: Timestamp

/// Wall-clock nanoseconds since the Unix epoch, for `Span` callers.
pub fn Fn() -> u64 { Now() }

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

use crate::Telemetry::Emit::Traces::Span::Fn as Span;
use crate::Telemetry::Runtime::Identity::Clock::Now::Fn as Now;
