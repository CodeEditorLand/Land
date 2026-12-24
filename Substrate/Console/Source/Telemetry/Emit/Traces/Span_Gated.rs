//! # Telemetry::Emit::Traces::Span_Gated: Span_Gated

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

use crate::Telemetry::Control::Switch::Enabled::Fn as Enabled;
use crate::Telemetry::Control::Config::Endpoint::Fn as Endpoint;
use crate::Telemetry::Runtime::Identity::Session::Fn as Session;
use crate::Telemetry::Runtime::Session::End::Fn as End;
use crate::Telemetry::Runtime::Transport::Spawn::Fn as Spawn;
use crate::Telemetry::Runtime::Transport::Post::Fn as Post;
use crate::Telemetry::Runtime::Identity::Trace::Fn as Trace;
use crate::Telemetry::Runtime::Identity::Clock::Next::Fn as Next;

/// Emit one span when `Gate` is true or the Console pipe is enabled; the
/// caller that already evaluated its own gate (e.g. an Element's
/// `Allowed::OTLP` check) passes `Gate = true` instead of flipping the
/// process-wide switch.
pub fn Fn(
	Name:&str,

	Tier:&str,

	Start:u64,

	End:u64,

	Attributes:&[(&str, &str)],

	Error:Option<&str>,

	Gate:bool,
) {
	Pulse::Capture::Fn::Fn(
		match Error {
			None => Evidential::Record::Word::Enum::Enum::Pass,

			Some(_) => Evidential::Record::Word::Enum::Enum::Fail,
		},
		&[Name, Tier],
	);

	if !(Gate || Enabled()) {
		return;
	}

	let mut AttributeList:Vec<serde_json::Value> =
		R!(Mapped(Attributes, |(Key, Value)| {
			serde_json::json!({
				"key": Key,
				"value": { "stringValue": Value },
			})
		}));

	AttributeList.push(serde_json::json!({
		"key": "land.tier",
		"value": { "stringValue": Tier },
	}));

	if let Some(Why) = Error {
		AttributeList.push(serde_json::json!({
			"key": "error",
			"value": { "stringValue": Why },
		}));
	}

	let Traces = serde_json::json!({
		"resourceSpans": [{
			"resource": serde_json::json!({
		"attributes": [
			{ "key": "service.name", "value": { "stringValue": format!("land-editor-{}", Tier) } },
			{ "key": "service.version", "value": { "stringValue": env!("CARGO_PKG_VERSION") } },
			{ "key": "land.tier", "value": { "stringValue": Tier } },
		],
	}),
			"scopeSpans": [{
				"scope": { "name": format!("land.{}", Tier), "version": env!("CARGO_PKG_VERSION") },
				"spans": [{
					"attributes": AttributeList,
					"endTimeUnixNano": End.to_string(),
					"kind": 1,
					"name": Name,
					"parentSpanId": Session(),
					"spanId": format!("{:016x}", Next()),
					"startTimeUnixNano": Start.to_string(),
					"status": { "code": (match Error {
		Some(_) => 2,

		None => 0,
	}) },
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
