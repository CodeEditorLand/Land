//! # Telemetry::Runtime::Identity::Identifier: Identifier



/// A nonzero random 64-bit identifier, for span and trace ids.
pub fn Fn() -> u64 {
	loop {
		let Value:u64 = rand::random();

		if Value != 0 {
			return Value;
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
