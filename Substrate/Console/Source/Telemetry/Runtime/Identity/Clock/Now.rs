//! # Telemetry::Runtime::Identity::Clock::Now: Now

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



/// Wall-clock nanoseconds since the Unix epoch.
pub(in crate::Telemetry) fn Fn() -> u64 {
	R!(
		SystemTime::now()
			|> Since(UNIX_EPOCH)
			|> Map(|Each| Each.as_nanos() as u64)
			|> Or(0)
	)
}
