//! # Telemetry::Runtime::Session::Record: Record

/// Record one Console command as a span and a log record.
pub fn Fn(
	Command: &str,

	Args: &[&str],

	Elapsed: Duration,

	Error: Option<&str>,
) {
	Pulse::Capture::Fn::Fn(
		match Error.is_none() {
			true => Evidential::Record::Word::Enum::RecordWord::Done,

			false => Evidential::Record::Word::Enum::RecordWord::Fail,
		},
		&[Command],
	);

	if !Enabled() {
		return;
	}

	COMMANDS.fetch_add(1, Ordering::Relaxed);

	let Succeeded = Error.is_none();

	let End = Now();

	let Start = End.saturating_sub(Elapsed.as_nanos() as u64);

	let SpanID = format!("{:016x}", Next());

	let TraceID = Trace();

	let mut AttributeList = vec![
		serde_json::json!({ "key": "repl.command", "value": { "stringValue": Command } }),
		serde_json::json!({ "key": "repl.args", "value": { "stringValue": Args.join(" ") } }),
		serde_json::json!({ "key": "repl.outcome", "value": { "stringValue": (match Succeeded {
		true => "ok",

		false => "error",
	}) } }),
		serde_json::json!({ "key": "repl.duration_ms", "value": { "stringValue": format!("{:.3}", Elapsed.as_secs_f64() * 1000.0) } }),
		serde_json::json!({ "key": "land.tier", "value": { "stringValue": "maintain" } }),
	];

	if let Some(Why) = Error {
		AttributeList.push(serde_json::json!({
			"key": "repl.error",
			"value": { "stringValue": Why },
		}));
	}

	let Attributes = serde_json::Value::Array(AttributeList);

	let Resource = serde_json::json!({
		"attributes": [
			{ "key": "service.name", "value": { "stringValue": "land-editor-maintain" } },
			{ "key": "service.version", "value": { "stringValue": env!("CARGO_PKG_VERSION") } },
			{ "key": "land.tier", "value": { "stringValue": "maintain" } },
		],
	});

	let Traces = serde_json::json!({
		"resourceSpans": [{
			"resource": Resource,
			"scopeSpans": [{
				"scope": { "name": "land.maintain.repl", "version": env!("CARGO_PKG_VERSION") },
				"spans": [{
					"attributes": Attributes,
					"endTimeUnixNano": End.to_string(),
					"kind": 1,
					"name": "repl.command",
					"parentSpanId": Session(),
					"spanId": SpanID,
					"startTimeUnixNano": Start.to_string(),
					"status": { "code": (match Succeeded {
		true => 0,

		false => 2,
	}) },
					"traceId": TraceID,
				}],
			}],
		}],
	})
	.to_string();

	let Logs = serde_json::json!({
		"resourceLogs": [{
			"resource": Resource,
			"scopeLogs": [{
				"logRecords": [{
					"attributes": Attributes,
					"body": { "stringValue": (match Error {
		Some(Why) => format!("repl {} -> error: {}", Command, Why),

		None => format!("repl {} -> ok", Command),
	}) },
					"observedTimeUnixNano": End.to_string(),
					"severityNumber": (match Succeeded {
		true => 9,

		false => 17,
	}),
					"severityText": (match Succeeded {
		true => "INFO",

		false => "ERROR",
	}),
					"spanId": SpanID,
					"timeUnixNano": End.to_string(),
					"traceId": TraceID,
				}],
				"scope": { "name": "land.maintain.repl", "version": env!("CARGO_PKG_VERSION") },
			}],
		}],
	})
	.to_string();

	let Base = Endpoint();

	Spawn(move || {
		Post(&Base, "/v1/traces", &Traces);

		Post(&Base, "/v1/logs", &Logs);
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
			Clock::{Next::Fn as Next, Now::Fn as Now},
			Session::Fn as Session,
			Trace::Fn as Trace,
		},
		Session::{End::Fn as End, Record::Fn as Record},
		Transport::{Post::Fn as Post, Spawn::Fn as Spawn},
	},
	State::Counters::COMMANDS::Const as COMMANDS,
};
