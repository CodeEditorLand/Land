//! # Telemetry: the shared REPL OTLP trace and log pipe
//!
//! ## What this is
//!
//! Lives in the `REPL` shared crate below every Element. One fire-and-forget
//! OTLP JSON POST per command: a span to `/v1/traces` and a log record to
//! `/v1/logs`, sharing one session trace id and hanging under one
//! `repl.session` root span. The endpoint is `Pipe` (or
//! `OTEL_EXPORTER_OTLP_ENDPOINT`), defaulting to the local collector at
//! `http://127.0.0.1:4318`.
//!
//! ## Why it exists
//!
//! The REPL is the live development surface over the Knowledge store. A span
//! and a log per command turn a session into one continuous trace without
//! writing anything into the repository: the collector owns the data.
//!
//! ## What it refuses
//!
//! - A silent write into the tree: the exporter only speaks HTTP.
//! - A blocking emit: the POST runs on its own thread with short timeouts.
//! - A second toggle: `Set` is the one switch, flipped by `telemetry on|off`.

use std::{
	collections::hash_map::DefaultHasher,
	hash::{Hash, Hasher},
	io::{Read, Write},
	net::{SocketAddr, TcpStream},
	sync::{
		Mutex,
		OnceLock,
		atomic::{AtomicI8, AtomicU64, Ordering},
	},
	time::{Duration, SystemTime, UNIX_EPOCH},
};

static ENABLED:AtomicI8 = AtomicI8::new(-1);

static ENDPOINT:OnceLock<Mutex<String>> = OnceLock::new();

static SENT:AtomicU64 = AtomicU64::new(0);

static FAILED:AtomicU64 = AtomicU64::new(0);

static TRACE:OnceLock<String> = OnceLock::new();

static SESSION:OnceLock<String> = OnceLock::new();

static SESSION_START:OnceLock<u64> = OnceLock::new();

static COMMANDS:AtomicU64 = AtomicU64::new(0);

static PENDING:OnceLock<Mutex<Vec<std::thread::JoinHandle<()>>>> =
	OnceLock::new();

static COUNTER:AtomicU64 = AtomicU64::new(0);

static LOCAL:OnceLock<Mutex<Dev::Ring>> = OnceLock::new();

fn Local() -> &'static Mutex<Dev::Ring> {
	LOCAL.get_or_init(|| Mutex::new(Dev::Ring::New(128)))
}

fn Capture(Word:Report::Word, Fields:&[&str]) {
	if let Ok(mut Each) = Local().lock() {
		Each.Push(Word, Fields);
	}
}

/// Take every record the local telemetry ring captured in this process.
pub fn Drained() -> Vec<Dev::Entry> {
	match Local().lock() {
		Ok(mut Each) => Each.Drain(),

		Err(_) => Vec::new(),
	}
}

/// Turn the pipe on or off for this process. Overrides the environment
/// default (`REPLTelemetry=on`), which is how a non-REPL Element enables it.
pub fn Set(On:bool) {
	ENABLED.store(
		match On {
			true => 1,

			false => 0,
		},
		Ordering::Relaxed,
	);
}

/// Whether the pipe is currently emitting.
pub fn Enabled() -> bool {
	match ENABLED.load(Ordering::Relaxed) {
		1 => true,

		0 => false,

		_ => {
			match R!(std::env::var("REPLTelemetry") |> Ok).as_deref() {
				Some("on") | Some("true") | Some("1") => true,

				_ => false,
			}
		},
	}
}

/// The collector base URL, resolved once from the environment and mutable
/// in-session through `Set_Endpoint`.
pub fn Endpoint() -> String {
	let Store = ENDPOINT.get_or_init(|| Mutex::new(Resolve_Endpoint()));

	let Guard = R!(Locked(Store));

	Guard.clone()
}

/// Point the pipe at another collector for the rest of the session.
pub fn Set_Endpoint(URL:&str) -> Result<(), String> {
	let URL = URL.trim().trim_end_matches('/');

	if URL.is_empty() {
		return Err(String::from("an endpoint needs a URL"));
	}

	let Store = ENDPOINT.get_or_init(|| Mutex::new(Resolve_Endpoint()));

	let mut Guard = R!(Locked(Store));

	*Guard = URL.to_string();

	Ok(())
}

/// `(sent, failed)` raw HTTP posts since start.
pub fn Stats() -> (u64, u64) {
	(SENT.load(Ordering::Relaxed), FAILED.load(Ordering::Relaxed))
}

fn Resolve_Endpoint() -> String {
	match std::env::var("Pipe").ok().filter(|Each| !Each.is_empty()).or_else(
		|| {
			std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
				.ok()
				.filter(|Each| !Each.is_empty())
		},
	) {
		Some(Value) => Value.trim_end_matches('/').to_string(),

		None => String::from("http://127.0.0.1:4318"),
	}
}

/// Open the session: remember when the REPL started and mint the root span id.
pub fn Begin() {
	let _ = SESSION_START.set(Now());

	let _ = SESSION.get_or_init(|| format!("{:016x}", Next()));
}

/// The root span id every command span hangs under.
fn Session() -> &'static str {
	SESSION.get_or_init(|| format!("{:016x}", Next()))
}

/// Record one REPL command as a span and a log record.
pub fn Record(
	Command:&str,

	Args:&[&str],

	Elapsed:Duration,

	Error:Option<&str>,
) {
	let CaptureWord = match Error.is_none() {
		true => Report::Word::Done,

		false => Report::Word::Fail,
	};

	Capture(CaptureWord, &[Command]);

	if !Enabled() {
		return;
	}

	COMMANDS.fetch_add(1, Ordering::Relaxed);

	let Succeeded = Error.is_none();

	let End = Now();

	let Start = End.saturating_sub(Elapsed.as_nanos() as u64);

	let SpanID = format!("{:016x}", Next());

	let TraceId = Trace();

	let ArgsJoined = Args.join(" ");

	let Outcome = match Succeeded {
		true => "ok",

		false => "error",
	};

	let DurationMs = format!("{:.3}", Elapsed.as_secs_f64() * 1000.0);

	let mut AttributeList = vec![
		serde_json::json!({ "key": "repl.command", "value": { "stringValue": Command } }),
		serde_json::json!({ "key": "repl.args", "value": { "stringValue": ArgsJoined } }),
		serde_json::json!({ "key": "repl.outcome", "value": { "stringValue": Outcome } }),
		serde_json::json!({ "key": "repl.duration_ms", "value": { "stringValue": DurationMs } }),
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

	let Status = match Succeeded {
		true => 0,

		false => 2,
	};

	let Traces = serde_json::json!({
		"resourceSpans": [{
			"resource": Resource,
			"scopeSpans": [{
				"scope": { "name": "land.maintain.repl", "version": env!("CARGO_PKG_VERSION") },
				"spans": [{
					"traceId": TraceId,
					"spanId": SpanID,
					"parentSpanId": Session(),
					"name": "repl.command",
					"kind": 1,
					"startTimeUnixNano": Start.to_string(),
					"endTimeUnixNano": End.to_string(),
					"attributes": Attributes,
					"status": { "code": Status },
				}],
			}],
		}],
	})
	.to_string();

	let Severity = match Succeeded {
		true => 9,

		false => 17,
	};

	let SeverityText = match Succeeded {
		true => "INFO",

		false => "ERROR",
	};

	let Body = match Error {
		Some(Why) => format!("repl {} -> error: {}", Command, Why),

		None => format!("repl {} -> ok", Command),
	};

	let Logs = serde_json::json!({
		"resourceLogs": [{
			"resource": Resource,
			"scopeLogs": [{
				"scope": { "name": "land.maintain.repl", "version": env!("CARGO_PKG_VERSION") },
				"logRecords": [{
					"timeUnixNano": End.to_string(),
					"observedTimeUnixNano": End.to_string(),
					"severityNumber": Severity,
					"severityText": SeverityText,
					"body": { "stringValue": Body },
					"traceId": TraceId,
					"spanId": SpanID,
					"attributes": Attributes,
				}],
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

/// Close the session with one root span covering the whole REPL run.
pub fn End() {
	if !Enabled() {
		return;
	}

	let Start = SESSION_START.get().copied().unwrap_or_else(Now);

	let End = Now();

	let TraceId = Trace();

	let SpanID = Session().to_string();

	let Count = COMMANDS.load(Ordering::Relaxed);

	let Attributes = serde_json::json!([
		{ "key": "repl.commands", "value": { "stringValue": Count.to_string() } },

		{ "key": "land.tier", "value": { "stringValue": "maintain" } },
	]);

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
					"traceId": TraceId,
					"spanId": SpanID,
					"name": "repl.session",
					"kind": 1,
					"startTimeUnixNano": Start.to_string(),
					"endTimeUnixNano": End.to_string(),
					"attributes": Attributes,
					"status": { "code": 0 },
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

/// Emit one span for any Element/tier. `Tier` names the service
/// (`land-editor-<Tier>`) and scope (`land.<Tier>`); the span hangs under the
/// session root when one is open.
pub fn Span(
	Name:&str,

	Tier:&str,

	Start:u64,

	End:u64,

	Attributes:&[(&str, &str)],

	Error:Option<&str>,
) {
	let CaptureWord = match Error {
		None => Report::Word::Pass,

		Some(_) => Report::Word::Fail,
	};

	Capture(CaptureWord, &[Name, Tier]);

	if !Enabled() {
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

	let Status = match Error {
		Some(_) => 2,

		None => 0,
	};

	let Resource = serde_json::json!({
		"attributes": [
			{ "key": "service.name", "value": { "stringValue": format!("land-editor-{}", Tier) } },
			{ "key": "service.version", "value": { "stringValue": env!("CARGO_PKG_VERSION") } },
			{ "key": "land.tier", "value": { "stringValue": Tier } },
		],
	});

	let Traces = serde_json::json!({
		"resourceSpans": [{
			"resource": Resource,
			"scopeSpans": [{
				"scope": { "name": format!("land.{}", Tier), "version": env!("CARGO_PKG_VERSION") },
				"spans": [{
					"traceId": Trace(),
					"spanId": format!("{:016x}", Next()),
					"parentSpanId": Session(),
					"name": Name,
					"kind": 1,
					"startTimeUnixNano": Start.to_string(),
					"endTimeUnixNano": End.to_string(),
					"attributes": AttributeList,
					"status": { "code": Status },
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

/// Emit one log record for any Element/tier. `Level` is `debug`, `info`,
/// `warn` or `error`.
pub fn Log(Message:&str, Tier:&str, Level:&str, Attributes:&[(&str, &str)]) {
	let CaptureWord = match Level.to_lowercase().as_str() {
		"error" | "warn" | "warning" => Report::Word::Warn,

		_ => Report::Word::Note,
	};

	Capture(CaptureWord, &[Tier, Level, Message]);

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
				"scope": { "name": format!("land.{}", Tier), "version": env!("CARGO_PKG_VERSION") },
				"logRecords": [{
					"timeUnixNano": Now.to_string(),
					"observedTimeUnixNano": Now.to_string(),
					"severityNumber": Severity,
					"severityText": SeverityText,
					"body": { "stringValue": Message },
					"traceId": Trace(),
					"spanId": format!("{:016x}", Next()),
					"attributes": AttributeList,
				}],
			}],
		}],
	})
	.to_string();

	let Base = Endpoint();

	Spawn(move || {
		Post(&Base, "/v1/logs", &Logs);
	});
}

/// Wait for every queued POST to finish before the process exits.
pub fn Flush() {
	if let Some(Mutex) = PENDING.get() {
		let Handles:Vec<std::thread::JoinHandle<()>> = {
			let mut Guard = R!(Locked(Mutex));

			Guard.drain(..).collect()
		};

		for Each in Handles {
			let _ = Each.join();
		}
	}
}

/// Spawn one export job and keep its handle so `Flush` can wait on it.
fn Spawn<Job:FnOnce() + Send + 'static>(Job:Job) {
	let Mutex = PENDING.get_or_init(|| Mutex::new(Vec::new()));

	let mut Guard = R!(Locked(Mutex));

	Guard.retain(|Each| !Each.is_finished());

	Guard.push(std::thread::spawn(Job));
}

/// One raw HTTP POST to the collector; returns whether it succeeded.
fn Post(Base:&str, Path:&str, Body:&str) -> bool {
	let WithoutScheme = R!(Base.strip_prefix("http://") |> Or(Base));

	let HostPort = match WithoutScheme.split_once('/') {
		Some((Host, _)) => Host,

		None => WithoutScheme,
	};

	let Ok(Address) = HostPort.parse::<SocketAddr>() else {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	};

	let Ok(mut Stream) =
		TcpStream::connect_timeout(&Address, Duration::from_millis(200))
	else {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	};

	let _ = Stream.set_write_timeout(Some(Duration::from_millis(200)));

	let _ = Stream.set_read_timeout(Some(Duration::from_millis(200)));

	let Request = format!(
		"POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: \
		 application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
		Path,
		HostPort,
		Body.len()
	);

	if Stream.write_all(Request.as_bytes()).is_err() {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	}

	if Stream.write_all(Body.as_bytes()).is_err() {
		FAILED.fetch_add(1, Ordering::Relaxed);

		return false;
	}

	let mut Buffer = [0u8; 16];

	let _ = Stream.read(&mut Buffer);

	SENT.fetch_add(1, Ordering::Relaxed);

	true
}

/// Wall-clock nanoseconds since the Unix epoch, for `Span` callers.
pub fn Timestamp() -> u64 { Now() }

/// The process-wide trace id for one REPL session.
fn Trace() -> &'static str {
	TRACE.get_or_init(|| {
		let High = Next() as u128;

		let Low = Next() as u128;

		format!("{:032x}", (High << 64) | Low)
	})
}

/// A per-span id.
fn Next() -> u64 {
	let mut Hasher = DefaultHasher::new();

	std::process::id().hash(&mut Hasher);

	Now().hash(&mut Hasher);

	COUNTER.fetch_add(1, Ordering::Relaxed).hash(&mut Hasher);

	Hasher.finish()
}

/// Wall-clock nanoseconds since the Unix epoch.
fn Now() -> u64 {
	R!(
		SystemTime::now()
			|> Since(UNIX_EPOCH)
			|> Map(|Each| Each.as_nanos() as u64)
			|> Or(0)
	)
}
