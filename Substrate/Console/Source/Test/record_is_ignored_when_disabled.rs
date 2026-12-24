//! # Console::Test::record_is_ignored_when_disabled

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
