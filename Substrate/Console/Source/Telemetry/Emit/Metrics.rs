//! # Telemetry::Emit::Metrics: OTLP metric emission
//!
//! ## Contract
//!
//! - `Metric_Gated::Fn(<Name>, <Tier>, <Count>, <Sum>, <Attributes>, <Gate>)`
//!   MUST emit one OTLP sum data point to `/v1/metrics` when `<Gate>` is true
//!   or the Console pipe is enabled; it is the host-neutral metrics call any
//!   crate may use without importing another crate's diagnostics.
//! - An empty metric name is refused without a post.
//! - `MUST` keep policy (compile-time features, `Trace` tags, per-host
//!   constants) with the caller; this module owns only the pipe and its gating
//!   switch.
//!
//! ## Limits
//!
//! - One data point per call: the caller aggregates; no histogram, gauge or
//!   exponential bucket is built here.
//! - The observation count travels as the `land.metric.count` attribute; the
//!   data point value is the caller's `Sum` as a double.

pub mod Metric_Gated;
