//! # Telemetry::Emit::Log: Log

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
use crate::Telemetry::Runtime::Transport::Spawn::Fn as Spawn;
use crate::Telemetry::Runtime::Transport::Post::Fn as Post;
use crate::Telemetry::Runtime::Identity::Trace::Fn as Trace;
use crate::Telemetry::Runtime::Identity::Clock::Next::Fn as Next;
use crate::Telemetry::Runtime::Identity::Clock::Now::Fn as Now;

/// Emit one log record for any Element/tier. `Level` is `debug`, `info`,
/// `warn` or `error`.
pub fn Fn(Message:&str, Tier:&str, Level:&str, Attributes:&[(&str, &str)]) {
	let CaptureWord = match Level.to_lowercase().as_str() {
		"error" | "warn" | "warning" => {
			Evidential::Record::Word::Enum::Enum::Warn
		},

		_ => Evidential::Record::Word::Enum::Enum::Note,
	};

	Pulse::Capture::Fn::Fn(CaptureWord, &[Tier, Level, Message]);

	if !Enabled() {
		return;
	}

	let (Severity, SeverityText) = match Level.to_lowercase().as_str() {
		"debug" => (5, "DEBUG"),

		"warn" | "warning" => (13, "WARN"),

		"error" => (17, "ERROR"),

		_ => (9, "INFO"),
	};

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

	let Resource = serde_json::json!({
		"attributes": [
			{ "key": "service.name", "value": { "stringValue": format!("land-editor-{}", Tier) } },
			{ "key": "service.version", "value": { "stringValue": env!("CARGO_PKG_VERSION") } },
			{ "key": "land.tier", "value": { "stringValue": Tier } },
		],
	});

	let Now = Now();

	let Logs = serde_json::json!({
		"resourceLogs": [{
			"resource": Resource,
			"scopeLogs": [{
				"logRecords": [{
					"attributes": AttributeList,
					"body": { "stringValue": Message },
					"observedTimeUnixNano": Now.to_string(),
					"severityNumber": Severity,
					"severityText": SeverityText,
					"spanId": format!("{:016x}", Next()),
					"timeUnixNano": Now.to_string(),
					"traceId": Trace(),
				}],
				"scope": { "name": format!("land.{}", Tier), "version": env!("CARGO_PKG_VERSION") },
			}],
		}],
	})
	.to_string();

	let Base = Endpoint();

	Spawn(move || {
		Post(&Base, "/v1/logs", &Logs);
	});
}
