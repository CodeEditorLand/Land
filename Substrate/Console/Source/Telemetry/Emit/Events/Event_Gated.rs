//! # Telemetry::Emit::Events::Event_Gated: Event_Gated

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

use crate::Telemetry::Emit::Traces::Span_Gated::Fn as Span_Gated;
use crate::Telemetry::Emit::Timestamp::Fn as Timestamp;
use crate::Telemetry::Runtime::Identity::Clock::Now::Fn as Now;

/// Emit one point-in-time event when `Gate` is true or the Console pipe is
/// enabled. This is the host-neutral observation call: any crate (a host, a
/// probe harness, a generated stub) may emit an event here without importing
/// another crate's diagnostics layer.
pub fn Fn(
	Name:&str,

	Tier:&str,

	Attributes:&[(&str, &str)],

	Gate:bool,
) {
	let Now = Timestamp();

	Span_Gated(Name, Tier, Now, Now, Attributes, None, Gate);
}
