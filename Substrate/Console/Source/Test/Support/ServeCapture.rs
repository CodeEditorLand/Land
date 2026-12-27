//! # Console::Test::Support::ServeCapture: Accept one HTTP POST on a loopback port and return the raw request bytes.

pub fn Fn() -> (u16, std::thread::JoinHandle<String>) {
	let Listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");

	let Port = Listener.local_addr().expect("local address").port();

	(
		Port,
		std::thread::spawn(move || {
			let (mut Stream, _) =
				Listener.accept().expect("accept one client");

			let _ = Stream.set_read_timeout(Some(Duration::from_secs(2)));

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
					let Length = String::from_utf8_lossy(&Buffer[..Head])
						.lines()
						.find_map(|Line| {
							Line.strip_prefix("Content-Length: ")
						})
						.and_then(|Value| {
							Value.trim().parse::<usize>().ok()
						})
						.unwrap_or(0);

					if Buffer.len() >= Head + 4 + Length {
						break;
					}
				}
			}

			let _ = Stream.write_all(
				b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n",
			);

			String::from_utf8_lossy(&Buffer).into_owned()
		}),
	)
}

use std::{
	io::{Read, Write},
	net::TcpListener,
	time::Duration,
};
