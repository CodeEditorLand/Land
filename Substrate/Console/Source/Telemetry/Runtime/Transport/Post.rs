//! # Telemetry::Runtime::Transport::Post: Post

/// One raw HTTP POST to the collector; returns whether it succeeded.
pub(crate) fn Fn(Base:&str, Path:&str, Body:&str) -> bool {
	let WithoutScheme = R!(Base.strip_prefix("http://") |> Or(Base));

	let HostPort = match WithoutScheme.split_once('/') {
		Some((Host, _)) => Host,

		None => WithoutScheme,
	};

	let Resolve_Timeout = Duration::from_secs(1);

	let Connect_Timeout = Duration::from_millis(200);

	let Some(Addresses) = Resolve(HostPort, Resolve_Timeout) else {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	};

	let mut Connected = None;

	for Address in Addresses {
		if let Ok(Stream) =
			TcpStream::connect_timeout(&Address, Connect_Timeout)
		{
			Connected = Some(Stream);

			break;
		}
	}

	let Some(mut Stream) = Connected else {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	};

	let _ = Stream.set_write_timeout(Some(Duration::from_millis(200)));

	let _ = Stream.set_read_timeout(Some(Duration::from_millis(200)));

	if Stream
		.write_all(
			format!(
				"POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: \
		 application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
				Path,
				HostPort,
				Body.len()
			)
			.as_bytes(),
		)
		.is_err()
	{
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	}

	if Stream.write_all(Body.as_bytes()).is_err() {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	}

	let mut Buffer = [0u8; 128];

	let mut Received:Vec<u8> = Vec::new();

	loop {
		match Stream.read(&mut Buffer) {
			Ok(0) => break,

			Ok(Count) => {
				Received.extend_from_slice(&Buffer[..Count]);

				if Received.windows(2).any(|Each| Each == b"\r\n")
					|| Received.contains(&b'\n')
					|| Received.len() >= 64
				{
					break;
				}
			},

			Err(_) => break,
		}
	}

	let Response = String::from_utf8_lossy(&Received);

	let Status = Response.lines().next().unwrap_or("");

	if !super::Status::Fn(Status) {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	}

	SENT.fetch_add(1, Ordering::Relaxed);

	true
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

use crate::Telemetry::{
	Runtime::Transport::Resolve::Fn as Resolve,
	State::Counters::{FAILED::Const as FAILED, SENT::Const as SENT},
};
