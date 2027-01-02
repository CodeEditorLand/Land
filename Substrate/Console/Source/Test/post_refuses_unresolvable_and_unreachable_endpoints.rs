//! # Console::Test::post_refuses_unresolvable_and_unreachable_endpoints: post refuses unresolvable and unreachable endpoints

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	let Before = Stats().1;

	assert!(
		!Post("http://no-such-host.invalid:4318", "/v1/traces", "{}"),
		"an unresolvable hostname fails"
	);

	assert!(
		Stats().1 >= Before + 1,
		"an unresolvable hostname increments failed"
	);

	let Before = Stats().1;

	assert!(
		!Post("http://127.0.0.1:1", "/v1/traces", "{}"),
		"a refused connection fails"
	);

	assert!(Stats().1 >= Before + 1, "a refused connection increments failed");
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
