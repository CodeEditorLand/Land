//! # Console::Test::post_refuses_unresolvable_and_unreachable_endpoints

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	assert!(
		!Post(
			"http://no-such-host.invalid:4318",
			"/v1/traces",
			"{}"
		),
		"an unresolvable hostname fails"
	);

	assert!(Stats().1 >= Stats().1 + 1);

	assert!(
		!Post("http://127.0.0.1:1", "/v1/traces", "{}"),
		"a refused connection fails"
	);

	assert!(Stats().1 >= Stats().1 + 1);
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
