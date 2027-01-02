//! # Console::Test::app_data_prefix_selects_mountain_entry: app data prefix selects mountain entry

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("ConsoleAppDataProbe", "");

	std::fs::create_dir_all(Root.join("land.editor.mountain-zeta"))
		.expect("zeta entry");

	std::fs::create_dir_all(Root.join("land.editor.mountain-alpha"))
		.expect("alpha entry");

	std::fs::create_dir_all(Root.join("land.editor.browser")).expect("other");

	assert_eq!(
		In(&Root.to_string_lossy().into_owned())
			.expect("a matching entry is found"),
		Root.join("land.editor.mountain-alpha").to_string_lossy().into_owned(),
		"the first matching entry by name is selected"
	);

	let Empty = Root.join("Empty");

	std::fs::create_dir_all(&Empty).expect("empty dir");

	assert!(
		In(&Empty.to_string_lossy()).is_none(),
		"a base with no matching entry yields none"
	);

	assert!(
		In(&Root.join("Absent").to_string_lossy()).is_none(),
		"an unreadable base yields none"
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::{
	io::{Read, Write},
	net::TcpListener,
	sync::Mutex,
	time::Duration,
};

use crate::{
	DevLog::Path::Detect_AppDataPrefix::In,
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
