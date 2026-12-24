//! # Console::Test::Support::ServeOnce: Accept one HTTP POST on a loopback port, drain its request and answer 204.

pub fn Fn() -> (u16, std::thread::JoinHandle<()>) {
	let Listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");

	let Port = Listener.local_addr().expect("local address").port();

	(
		Port,
		std::thread::spawn(move || {
			loop {
				let (mut Stream, _) =
					Listener.accept().expect("accept one client");

				let _ = Stream.set_read_timeout(Some(Duration::from_secs(1)));

				let mut Buffer = Vec::new();

				let mut Chunk = [0u8; 1024];

				loop {
					let Read = Stream.read(&mut Chunk).unwrap_or(0);

					if Read == 0 {
						break;
					}

					Buffer.extend_from_slice(&Chunk[..Read]);

					if let Some(Head) =
						Buffer.windows(4).position(|Each| Each == b"\r\n\r\n")
					{
						if Buffer.len()
							>= Head
								+ 4
								+ String::from_utf8_lossy(&Buffer[..Head])
									.lines()
									.find_map(|Line| {
										Line.strip_prefix("Content-Length: ")
									})
									.and_then(|Value| {
										Value.trim().parse::<usize>().ok()
									})
									.unwrap_or(0)
						{
							break;
						}
					}
				}

				if Buffer.is_empty() {
					continue;
				}

				let _ = Stream.write_all(
					b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n",
				);

				break;
			}
		}),
	)
}

use std::{
	io::{Read, Write},
	net::TcpListener,
	sync::Mutex,
	time::Duration,
};
use crate::Telemetry::Control::Config::{
	Endpoint::Fn as Endpoint,
	Set_Endpoint::Fn as Set_Endpoint,
};
use crate::Telemetry::Control::Metrics::Stats::Fn as Stats;
use crate::Telemetry::Control::Switch::{
	Enabled::Fn as Enabled,
	Set::Fn as Set,
};
use crate::Telemetry::Runtime::Session::Record::Fn as Record;
use crate::Telemetry::Runtime::Transport::Post::Fn as Post;

use crate::Test::Support::Lock::Const as Lock;
