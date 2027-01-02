//! # Console::Test::record_is_ignored_when_disabled: record is ignored when disabled

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	Set(false);

	let Before = Stats();

	Record("state", &[], Duration::from_millis(1), None);

	assert_eq!(
		Stats(),
		Before,
		"a disabled pipe records nothing and spawns nothing"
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
