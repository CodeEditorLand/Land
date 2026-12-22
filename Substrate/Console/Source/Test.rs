//! # Test: the shared Console telemetry pipe
//!
//! ## Contract
//!
//! - Each test MUST toggle a process-global switch and restore it under one
//!   shared lock.
//! - Concurrent mutation of the switches MUST be refused; tests leave defaults
//!   as found.
//!
//! ## Limits
//!
//! - Serialised through the test lock.
//! - Telemetry tests only; no production code.

use std::{
	io::{Read, Write},
	net::TcpListener,
	sync::Mutex,
	time::Duration,
};

use crate::Telemetry;

/// One lock for every test that reads or writes the process-global switches.
static Lock:Mutex<()> = Mutex::new(());

/// Accept one HTTP POST on a loopback port, drain its request and answer 204.
fn Serve_Once() -> (u16, std::thread::JoinHandle<()>) {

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

#[test]
fn set_controls_enabled() {

	let _Guard = R!(Locked(Lock));

	Telemetry::Set(true);

	assert!(Telemetry::Enabled());

	Telemetry::Set(false);

	assert!(!Telemetry::Enabled());
}

#[test]
fn endpoint_trims_and_refuses_empty() {

	let _Guard = R!(Locked(Lock));

	assert!(
		Telemetry::Set_Endpoint("  http://127.0.0.1:4318/  ").is_ok(),

		"a URL with padding and a trailing slash is accepted"
	);

	assert_eq!(Telemetry::Endpoint(), "http://127.0.0.1:4318");

	assert!(Telemetry::Set_Endpoint("   ").is_err());

	assert!(Telemetry::Set_Endpoint("").is_err());

	let _ = Telemetry::Set_Endpoint("http://127.0.0.1:4318");
}

#[test]
fn record_is_ignored_when_disabled() {

	let _Guard = R!(Locked(Lock));

	Telemetry::Set(false);

	let Before = Telemetry::Stats();

	Telemetry::Record("state", &[], Duration::from_millis(1), None);

	assert_eq!(
		Telemetry::Stats(),

		Before,

		"a disabled pipe records nothing and spawns nothing"
	);
}

#[test]
fn post_resolves_hostname_endpoint() {

	let _Guard = R!(Locked(Lock));

	let (Port, Server) = Serve_Once();

	// macOS can delay the first loopback connect past the 200 ms budget, so
	// warm the listener before timing the hostname POST.
	let Warm = std::net::TcpStream::connect(("127.0.0.1", Port))
		.expect("warm loopback");

	drop(Warm);

	assert!(
		Telemetry::Post(
			&format!("http://localhost:{Port}"),

			"/v1/traces",

			"{}"
		),

		"a hostname endpoint resolves through ToSocketAddrs and posts"
	);

	Server.join().expect("loopback server joins");

	assert!(
		Telemetry::Stats().0 >= Telemetry::Stats().0 + 1,

		"a successful hostname post increments sent"
	);
}

#[test]
fn post_refuses_unresolvable_and_unreachable_endpoints() {

	let _Guard = R!(Locked(Lock));

	assert!(
		!Telemetry::Post(
			"http://no-such-host.invalid:4318",

			"/v1/traces",

			"{}"
		),

		"an unresolvable hostname fails"
	);

	assert!(Telemetry::Stats().1 >= Telemetry::Stats().1 + 1);

	assert!(
		!Telemetry::Post("http://127.0.0.1:1", "/v1/traces", "{}"),

		"a refused connection fails"
	);

	assert!(Telemetry::Stats().1 >= Telemetry::Stats().1 + 1);
}
