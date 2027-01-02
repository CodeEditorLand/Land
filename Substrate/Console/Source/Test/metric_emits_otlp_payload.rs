//! # Console::Test::metric_emits_otlp_payload: metric emits otlp payload

#[test]
fn Fn() {
	let _Guard = R!(Locked(Lock));

	let Was = Enabled();

	let (Port, Server) = Serve_Capture();

	Set_Endpoint(&format!("http://127.0.0.1:{Port}"))
		.expect("point the pipe at the loopback collector");

	let Before = Stats();

	Metric_Gated(
		"mountain.actor.settled",
		"mountain",
		3,
		12.5,
		&[("actor.kind", "install")],
		true,
	);

	let Request = Server.join().expect("loopback server joins");

	assert!(Stats().0 >= Before.0 + 1, "an emitted metric increments sent");

	let (Head, Body) = Request
		.split_once("\r\n\r\n")
		.expect("captured request carries a head and body");

	assert!(
		Head.starts_with("POST /v1/metrics HTTP/1.1"),
		"metric posts to the OTLP metrics path: {}",
		Head.lines().next().unwrap_or("")
	);

	let Payload: serde_json::Value =
		serde_json::from_str(Body).expect("metric body is JSON");

	let Metric =
		&Payload["resourceMetrics"][0]["scopeMetrics"][0]["metrics"][0];

	assert_eq!(Metric["name"], "mountain.actor.settled");

	assert_eq!(Metric["sum"]["dataPoints"][0]["asDouble"], 12.5);

	assert_eq!(
		Metric["sum"]["dataPoints"][0]["attributes"][0]["value"]["stringValue"],
		"install"
	);

	let Attributes = Metric["sum"]["dataPoints"][0]["attributes"]
		.as_array()
		.expect("data point carries attributes");

	assert!(
		Attributes.iter().any(|Each| {
			Each["key"] == "land.metric.count"
				&& Each["value"]["intValue"] == "3"
		}),
		"the observation count travels as land.metric.count"
	);

	assert!(
		Attributes.iter().any(|Each| {
			Each["key"] == "land.tier"
				&& Each["value"]["stringValue"] == "mountain"
		}),
		"the tier travels as land.tier"
	);

	assert_eq!(
		Payload["resourceMetrics"][0]["resource"]["attributes"][0]["value"]["stringValue"],
		"land-editor-mountain"
	);

	// A disabled pipe and a closed gate emit nothing; an empty name is refused
	// even with the gate open.
	Set(false);

	let Quiet = Stats();

	Metric_Gated("mountain.actor.settled", "mountain", 1, 1.0, &[], false);

	Metric_Gated("", "mountain", 1, 1.0, &[], true);

	assert_eq!(Stats(), Quiet, "closed gate and empty name post nothing");

	Set(Was);
}

use crate::{
	Telemetry::{
		Control::{
			Config::Set_Endpoint::Fn as Set_Endpoint,
			Metrics::Stats::Fn as Stats,
			Switch::{Enabled::Fn as Enabled, Set::Fn as Set},
		},
		Emit::Metrics::Metric_Gated::Fn as Metric_Gated,
	},
	Test::Support::{Lock::Const as Lock, ServeCapture::Fn as Serve_Capture},
};
