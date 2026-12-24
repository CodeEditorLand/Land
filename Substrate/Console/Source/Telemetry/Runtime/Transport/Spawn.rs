//! # Telemetry::Runtime::Transport::Spawn: Spawn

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

use crate::Telemetry::State::Session::PENDING::Const as PENDING;
use crate::Telemetry::Control::Flush::Fn as Flush;
use crate::Telemetry::Runtime::Transport::Spawn::Fn as Spawn;

/// Spawn one export job and keep its handle so `Flush` can wait on it.
fn Spawn<Job:FnOnce() + Send + 'static>(Job:Job) {
	let Mutex = PENDING.get_or_init(|| Mutex::new(Vec::new()));

	let mut Guard = R!(Locked(Mutex));

	Guard.retain(|Each| !Each.is_finished());

	Guard.push(std::thread::spawn(Job));
}
