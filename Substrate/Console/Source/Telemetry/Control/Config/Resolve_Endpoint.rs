//! # Telemetry::Control::Config::Resolve_Endpoint: Resolve_Endpoint

pub(in crate::Telemetry) fn Fn() -> String {

	match Hosted::Environment::Typed::ReadPipe()
		.filter(|Each| !Each.is_empty())
		.or_else(|| {
			Hosted::Environment::Typed::ReadOTelExporterOTLPEndpoint()
				.filter(|Each| !Each.is_empty())
		}) {
		Some(Value) => Value.trim_end_matches('/').to_string(),

		None => String::from("http://127.0.0.1:4318"),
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
