//! # Console::Test::post_resolves_hostname_endpoint

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	let (Port, Server) = Serve_Once();

	// macOS can delay the first loopback connect past the 200 ms budget, so
	// warm the listener before timing the hostname POST.
	let Warm = std::net::TcpStream::connect(("127.0.0.1", Port))
		.expect("warm loopback");

	drop(Warm);

	assert!(
		Post(
			&format!("http://localhost:{Port}"),
			"/v1/traces",
			"{}"
		),
		"a hostname endpoint resolves through ToSocketAddrs and posts"
	);

	Server.join().expect("loopback server joins");

	assert!(
		Stats().0 >= Stats().0 + 1,
		"a successful hostname post increments sent"
	);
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
use crate::Test::Support::ServeOnce::Fn as Serve_Once;
