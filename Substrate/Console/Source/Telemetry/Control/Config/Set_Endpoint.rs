//! # Telemetry::Control::Config::Set_Endpoint: Set_Endpoint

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

use crate::Telemetry::State::Control::ENDPOINT::Const as ENDPOINT;
use crate::Telemetry::Control::Config::Resolve_Endpoint::Fn as Resolve_Endpoint;

/// Point the pipe at another collector for the rest of the session.
pub fn Fn(URL:&str) -> Result<(), String> {
	let URL = URL.trim().trim_end_matches('/');

	if URL.is_empty() {
		return Err(String::from("an endpoint needs a URL"));
	}

	let Store = ENDPOINT.get_or_init(|| Mutex::new(Resolve_Endpoint()));

	let mut Guard = R!(Locked(Store));

	*Guard = URL.to_string();

	Ok(())
}
