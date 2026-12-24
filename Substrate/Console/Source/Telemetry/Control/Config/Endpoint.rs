//! # Telemetry::Control::Config::Endpoint: Endpoint

/// The collector base URL, resolved once from the environment and mutable
/// in-session through `Set_Endpoint`.
pub fn Fn() -> String {
	let Store = ENDPOINT.get_or_init(|| Mutex::new(Resolve_Endpoint()));

	R!(Locked(Store)).clone()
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

use crate::Telemetry::State::Control::ENDPOINT::Const as ENDPOINT;
use crate::Telemetry::Control::Config::Set_Endpoint::Fn as Set_Endpoint;
use crate::Telemetry::Control::Config::Resolve_Endpoint::Fn as Resolve_Endpoint;
