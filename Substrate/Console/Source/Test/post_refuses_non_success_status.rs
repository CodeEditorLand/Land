//! # Console::Test::post_refuses_non_success_status: post refuses non success status

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	let (Port, Server) = Serve_Status(500);

	let Before = Stats();

	assert!(
		!Post(&format!("http://127.0.0.1:{Port}"), "/v1/traces", "{}"),
		"a 500 response is a failed post"
	);

	Server.join().expect("loopback server joins");

	let After = Stats();

	assert!(After.1 >= Before.1 + 1, "a non-success status increments failed");

	assert_eq!(
		After.0, Before.0,
		"a non-success status is not counted as sent"
	);

	let (Port, Server) = Serve_Status(204);

	let Before = Stats();

	assert!(
		Post(&format!("http://127.0.0.1:{Port}"), "/v1/traces", "{}"),
		"a 204 response is a successful post"
	);

	Server.join().expect("loopback server joins");

	let After = Stats();

	assert!(After.0 >= Before.0 + 1, "a successful status increments sent");

	assert_eq!(
		After.1, Before.1,
		"a successful status is not counted as failed"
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
	Test::Support::{Lock::Const as Lock, ServeStatus::Fn as Serve_Status},
};
