//! # Telemetry: the shared Console OTLP trace and log pipe
//!
//! ## Contract
//!
//! - One fire-and-forget OTLP JSON POST per command MUST emit a span to `/v1/traces` and a log to `/v1/logs`, sharing one session trace id under one `repl.session` root span; endpoint is `Pipe`/`OTEL_EXPORTER_OTLP_ENDPOINT` defaulting to `http://127.0.0.1:4318`.
//! - A silent tree write, a blocking emit, or a second toggle MUST be refused;
//!   `Set` is the one switch.
//! - `Runtime::Identity::Identifier::Fn()` MUST return a nonzero random 64-bit
//!   identifier for span ids.
//! - `Emit::Traces::Span_Gated::Fn(<...>, <Gate>)` MUST emit when `<Gate>` is
//!   true or the pipe is enabled; `Emit::Traces::Span::Fn` is the
//!   enabled-pipe-only form.
//! - `Emit::Events::Event_Gated::Fn(<Name>, <Tier>, <Attributes>, <Gate>)` MUST
//!   emit a zero-duration span (a point event) through the same pipe; it is the
//!   host-neutral observation call any crate (a host, a probe harness, a
//!   generated stub) may use without importing another crate's diagnostics.
//! - `Emit::Metrics::Metric_Gated::Fn(<Name>, <Tier>, <Count>, <Sum>,
//!   <Attributes>, <Gate>)` MUST emit one OTLP sum data point to `/v1/metrics`
//!   under the same gate and pipe; an empty name is refused.
//! - `MUST` keep policy (compile-time features, `Trace` tags, per-host
//!   constants) with the caller; this module owns only the pipe and its gating
//!   switch.
//!
//! ## Limits
//!
//! - HTTP only; the collector owns data.
//! - The POST runs on its own thread with short timeouts.

pub mod State;

pub mod Control;

pub mod Emit;

pub mod Runtime;
