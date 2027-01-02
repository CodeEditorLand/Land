//! # Console::Test::post_resolves_hostname_endpoint: post resolves hostname endpoint

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	let (Port, Server) = Serve_Once();

	// macOS can delay the first loopback connect past the 200 ms budget, so
	// warm the listener before timing the hostname POST.
	let Warm = std::net::TcpStream::connect(("127.0.0.1", Port))
		.expect("warm loopback");

	drop(Warm);

	let Before = Stats().0;

	assert!(
		Post(&format!("http://localhost:{Port}"), "/v1/traces", "{}"),
		"a hostname endpoint resolves through ToSocketAddrs and posts"
	);

	Server.join().expect("loopback server joins");

	assert!(
		Stats().0 >= Before + 1,
		"a successful hostname post increments sent"
	);
}

use std::{
	io::{Read, Write},
	net::TcpListener,
	sync::Mutex,
	time::Duration,
};

use crate::{
	Telemetry::{
		Control::{
			Config::{
				Endpoint::Fn as Endpoint,
				Set_Endpoint::Fn as Set_Endpoint,
			},
			Metrics::Stats::Fn as Stats,
			Switch::{Enabled::Fn as Enabled, Set::Fn as Set},
		},
		Runtime::{Session::Record::Fn as Record, Transport::Post::Fn as Post},
	},
	Test::Support::{Lock::Const as Lock, ServeOnce::Fn as Serve_Once},
};
