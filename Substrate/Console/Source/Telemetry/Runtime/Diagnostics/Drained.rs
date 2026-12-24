//! # Telemetry::Runtime::Diagnostics::Drained: Drained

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

use crate::Telemetry::Runtime::Diagnostics::Drained::Fn as Drained;

/// Take every record the process-wide development ring captured.
pub fn Fn() -> Vec<Pulse::Record::Entry::Struct> {
	Pulse::Capture::Drain::Fn()
}
