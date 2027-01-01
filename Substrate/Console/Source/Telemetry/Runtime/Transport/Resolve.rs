//! # Telemetry::Runtime::Transport::Resolve: Resolve

/// Resolve `HostPort` through `ToSocketAddrs`, bounded by `Timeout`.
pub(in crate::Telemetry) fn Fn(
	HostPort: &str,

	Timeout: Duration,
) -> Option<Vec<SocketAddr>> {
	let (Sender, Receiver) = mpsc::channel();

	let Host = HostPort.to_string();

	let _ =
		Hosted::Execution::Spawn::Thread("telemetry-resolve", 0, move || {
			let _ = Sender.send(
				Host.as_str()
					.to_socket_addrs()
					.ok()
					.map(|Each| Each.collect::<Vec<_>>()),
			);
		})
		.expect("telemetry resolve thread");

	Receiver.recv_timeout(Timeout).ok().flatten()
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

use crate::Telemetry::Runtime::Transport::Resolve::Fn as Resolve;
