//! # Environment::Emit::Emit_Telemetry: Emit_Telemetry

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;



/// Emit the OTLP telemetry sentinel values as `cargo:rustc-env` with defaults.
pub fn Fn(
	Directives:&mut Build,

	Environment:&BBTreeMap<String, String>,
) {
	let Get = |Key:&str, Default:&str| {
		Environment.get(Key).cloned().unwrap_or_else(|| Default.to_string())
	};

	let Pipe = Get("Pipe", "http://127.0.0.1:4318");

	let Emit = Get("Emit", "true");

	let TelemetryCapture = Get("Capture", "true");

	let TraceFilter = Get("Trace", "all");

	Directives.Set("Pipe", &Pipe);

	Directives.Set("Emit", &Emit);

	Directives.Set("Capture", &TelemetryCapture);

	Directives.Set("Trace", &TraceFilter);
}
