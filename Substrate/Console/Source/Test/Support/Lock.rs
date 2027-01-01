//! # Console::Test::Support::Lock: One lock for every test that reads or writes the process-global switches.

pub static Const: Mutex<()> = Mutex::new(());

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
	Test::Support::ServeOnce::Fn as Serve_Once,
};
