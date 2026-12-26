//! # Console::Test::app_data_prefix_selects_mountain_entry

#[test]
fn Fn() {
	let Root = std::env::temp_dir()
		.join(format!("ConsoleAppDataProbe-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("temp root");

	std::fs::create_dir_all(Root.join("land.editor.mountain-zeta"))
		.expect("zeta entry");

	std::fs::create_dir_all(Root.join("land.editor.mountain-alpha"))
		.expect("alpha entry");

	std::fs::create_dir_all(Root.join("land.editor.browser")).expect("other");

	let Base = Root.to_string_lossy().into_owned();

	let Found = In(&Base).expect("a matching entry is found");

	assert_eq!(
		Found,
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

	let _ = std::fs::remove_dir_all(&Root);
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
