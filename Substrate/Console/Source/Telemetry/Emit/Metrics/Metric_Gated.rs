//! # Telemetry::Emit::Metrics::Metric_Gated: Metric_Gated

/// Emit one OTLP sum data point when `Gate` is true or the Console pipe is
/// enabled; the caller that already evaluated its own gate (e.g. an Element's
/// `Allowed::OTLP` check) passes `Gate = true` instead of flipping the
/// process-wide switch.
pub fn Fn(
	Name: &str,

	Tier: &str,

	Count: u64,

	Sum: f64,

	Attributes: &[(&str, &str)],

	Gate: bool,
) {
	if Name.is_empty() {
		return;
	}

	Pulse::Capture::Fn::Fn(
		Evidential::Record::Word::Enum::RecordWord::Pass,
		&[Name, Tier],
	);

	if !(Gate || Enabled()) {
		return;
	}

	let mut AttributeList: Vec<serde_json::Value> =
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

	AttributeList.push(serde_json::json!({
		"key": "land.metric.count",
		"value": { "intValue": Count.to_string() },
	}));

	let Now = Now();

	let Metrics = serde_json::json!({
		"resourceMetrics": [{
			"resource": {
				"attributes": [
					{ "key": "service.name", "value": { "stringValue": format!("land-editor-{}", Tier) } },
					{ "key": "service.version", "value": { "stringValue": env!("CARGO_PKG_VERSION") } },
					{ "key": "land.tier", "value": { "stringValue": Tier } },
				],
			},
			"scopeMetrics": [{
				"metrics": [{
					"name": Name,
					"sum": {
						"aggregationTemporality": 1,
						"dataPoints": [{
							"asDouble": Sum,
							"attributes": AttributeList,
							"startTimeUnixNano": Now.to_string(),
							"timeUnixNano": Now.to_string(),
						}],
						"isMonotonic": false,
					},
					"unit": "1",
				}],
				"scope": { "name": format!("land.{}", Tier), "version": env!("CARGO_PKG_VERSION") },
			}],
		}],
	})
	.to_string();

	let Base = Endpoint();

	Spawn(move || {
		Post(&Base, "/v1/metrics", &Metrics);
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
		Identity::Clock::Now::Fn as Now,
		Transport::{Post::Fn as Post, Spawn::Fn as Spawn},
	},
};
