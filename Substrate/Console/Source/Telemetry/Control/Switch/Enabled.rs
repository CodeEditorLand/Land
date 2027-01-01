//! # Telemetry::Control::Switch::Enabled: Enabled

/// Whether the pipe is currently emitting.
pub fn Fn() -> bool {

	let mut Current = ENABLED.load(Ordering::Relaxed);

	if Current < 0 {
		let Default = matches!(
			Hosted::Environment::Read::String(
				Hosted::Environment::Typed::ConsoleTelemetry
			)
			.as_deref(),

			Some("on") | Some("true") | Some("1")
		);

		let New = match Default {
			true => 1,

			false => 0,
		};

		// Resolve the environment default once. A concurrent explicit `Set`
		// wins; `compare_exchange` keeps this write from overwriting it.
		Current = match ENABLED.compare_exchange(
			-1,

			New,

			Ordering::Relaxed,

			Ordering::Relaxed,
		) {
			Ok(_) => New,

			Err(Actual) => Actual,
		};
	}

	Current == 1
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

use crate::Telemetry::State::Control::ENABLED::Const as ENABLED;
