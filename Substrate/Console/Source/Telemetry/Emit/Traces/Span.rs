//! # Telemetry::Emit::Traces::Span: Span

/// Emit one span for any Element/tier. `Tier` names the service
/// (`land-editor-<Tier>`) and scope (`land.<Tier>`); the span hangs under the
/// session root when one is open.
pub fn Fn(
	Name:&str,

	Tier:&str,

	Start:u64,

	End:u64,

	Attributes:&[(&str, &str)],

	Error:Option<&str>,
) {
	Span_Gated(Name, Tier, Start, End, Attributes, Error, false);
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

use crate::Telemetry::Runtime::Session::End::Fn as End;
use crate::Telemetry::Emit::Traces::Span_Gated::Fn as Span_Gated;
