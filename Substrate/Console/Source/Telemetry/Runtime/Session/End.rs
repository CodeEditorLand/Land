//! # Telemetry::Runtime::Session::End: End

/// Close the session with one root span covering the whole Console run.
pub fn Fn() {

	if !Enabled() {
		return;
	}

	let Traces = serde_json::json!({
		"resourceSpans": [{
			"resource": serde_json::json!({
		"attributes": [
			{ "key": "service.name", "value": { "stringValue": "land-editor-maintain" } },
			{ "key": "service.version", "value": { "stringValue": env!("CARGO_PKG_VERSION") } },
			{ "key": "land.tier", "value": { "stringValue": "maintain" } },
		],
	}),
			"scopeSpans": [{
				"scope": { "name": "land.maintain.repl", "version": env!("CARGO_PKG_VERSION") },
				"spans": [{
					"attributes": serde_json::json!([
		{ "key": "repl.commands", "value": { "stringValue": COMMANDS.load(Ordering::Relaxed).to_string() } },

		{ "key": "land.tier", "value": { "stringValue": "maintain" } },
	]),
					"endTimeUnixNano": Now().to_string(),
					"kind": 1,
					"name": "repl.session",
					"spanId": Session().to_string(),
					"startTimeUnixNano": SESSION_START.get().copied().unwrap_or_else(Now).to_string(),
					"status": { "code": 0 },
					"traceId": Trace(),
				}],
			}],
		}],
	})
	.to_string();

	let Base = Endpoint();

	Spawn(move || {
		Post(&Base, "/v1/traces", &Traces);
	});
}

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	io::{Read, Write},
	net::{SocketAddr, TcpStream, ToSocketAddrs},
	sync::{
		Mutex,
		OnceLock,
		atomic::{AtomicI8, AtomicU64, Ordering},
		mpsc,
	},
	time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::Telemetry::{
	Control::{
		Config::Endpoint::Fn as Endpoint,
		Switch::Enabled::Fn as Enabled,
	},
	Runtime::{
		Identity::{
			Clock::Now::Fn as Now,
			Session::Fn as Session,
			Trace::Fn as Trace,
		},
		Transport::{Post::Fn as Post, Spawn::Fn as Spawn},
	},
	State::{
		Counters::COMMANDS::Const as COMMANDS,
		Session::SESSION_START::Const as SESSION_START,
	},
};
