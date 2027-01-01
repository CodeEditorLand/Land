//! # Telemetry::Control::Flush: Flush

/// Wait for every queued POST to finish before the process exits.
pub fn Fn() {

	if let Some(Mutex) = PENDING.get() {
		let Handles:Vec<std::thread::JoinHandle<()>> = {
			let mut Guard = R!(Locked(Mutex));

			Guard.drain(..).collect()
		};

		for Each in Handles {
			let _ = Each.join();
		}
	}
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

use crate::Telemetry::State::Session::PENDING::Const as PENDING;
