//! # Console::Test::endpoint_trims_and_refuses_empty: endpoint trims and refuses empty

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	assert!(
		Set_Endpoint("  http://127.0.0.1:4318/  ").is_ok(),
		"a URL with padding and a trailing slash is accepted"
	);

	assert_eq!(Endpoint(), "http://127.0.0.1:4318");

	assert!(Set_Endpoint("   ").is_err());

	assert!(Set_Endpoint("").is_err());

	let _ = Set_Endpoint("http://127.0.0.1:4318");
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
