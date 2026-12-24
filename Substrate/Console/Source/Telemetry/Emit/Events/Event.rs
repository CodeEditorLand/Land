//! # Telemetry::Emit::Events::Event: Event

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
use crate::Telemetry::Emit::Events::Event_Gated::Fn as Event_Gated;

/// Emit one point-in-time event (a zero-duration span) for any
/// Element/tier. Same pipe and payload as `Span_Gated`; `Tier` names the
/// service and scope.
pub fn Fn(Name:&str, Tier:&str, Attributes:&[(&str, &str)]) {
	Event_Gated(Name, Tier, Attributes, false);
}
