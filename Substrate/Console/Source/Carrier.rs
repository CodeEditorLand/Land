//! # Console::Carrier: canonical Container rows for telemetry spans, events and metrics
//!
//! ## Contract
//!
//! - `TelemetrySpanKind`, `TelemetryEventKind` and `TelemetryMetricKind` are
//!   the canonical Container subjects for Console telemetry; each `*Row` alias
//!   is `Carrier::Container<*Kind>`.
//! - `Metric_Measure(&TelemetryMetricRow)` projects a metric row onto the
//!   canonical `Carrier::ContainerMeasure` (1 Container = 1 C count).
//!
//! ## Limits
//!
//! - Row projection only; the OTLP pipe, gating switch and dev log stay in the
//!   existing modules.

/// Typed body of one telemetry span row.
pub mod TelemetrySpanBody {
	/// One telemetry span row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierTelemetrySpanBody {
		/// Span name.
		pub Name: String,

		/// Session trace identity.
		pub TraceID: String,

		/// Span identity.
		pub SpanID: String,

		/// Telemetry tier label.
		pub Tier: String,

		/// Attribute pairs.
		pub Attributes: Vec<(String, String)>,

		/// Producing verb or binary.
		pub Provenance: String,
	}
}

/// Validates one telemetry span row body.
pub fn Validate_Telemetry_Span(
	Body: &TelemetrySpanBody::CarrierTelemetrySpanBody,
) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("telemetry-span: name must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	TelemetrySpanKind,

	"TelemetrySpan",

	TelemetrySpanBody::CarrierTelemetrySpanBody,

	Validate_Telemetry_Span
);

/// Canonical telemetry span Container row alias.
pub type TelemetrySpanRow = ::Carrier::Container<TelemetrySpanKind>;

/// Typed body of one telemetry event row.
pub mod TelemetryEventBody {
	/// One telemetry event row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierTelemetryEventBody {
		/// Event name.
		pub Name: String,

		/// Telemetry tier label.
		pub Tier: String,

		/// Attribute pairs.
		pub Attributes: Vec<(String, String)>,

		/// Producing verb or binary.
		pub Provenance: String,
	}
}

/// Validates one telemetry event row body.
pub fn Validate_Telemetry_Event(
	Body: &TelemetryEventBody::CarrierTelemetryEventBody,
) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("telemetry-event: name must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	TelemetryEventKind,

	"TelemetryEvent",

	TelemetryEventBody::CarrierTelemetryEventBody,

	Validate_Telemetry_Event
);

/// Canonical telemetry event Container row alias.
pub type TelemetryEventRow = ::Carrier::Container<TelemetryEventKind>;

/// Typed body of one telemetry metric row.
pub mod TelemetryMetricBody {
	/// One telemetry metric row body.
	#[derive(Debug, Clone, PartialEq, Default)]
	pub struct CarrierTelemetryMetricBody {
		/// Metric name.
		pub Name: String,

		/// Telemetry tier label.
		pub Tier: String,

		/// Metric count as a canonical Container count.
		pub Count: ::Carrier::ContainerCount,

		/// Metric sum value.
		pub Sum: f64,

		/// Attribute pairs.
		pub Attributes: Vec<(String, String)>,

		/// Producing verb or binary.
		pub Provenance: String,
	}
}

/// Validates one telemetry metric row body.
pub fn Validate_Telemetry_Metric(
	Body: &TelemetryMetricBody::CarrierTelemetryMetricBody,
) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("telemetry-metric: name must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	TelemetryMetricKind,

	"TelemetryMetric",

	TelemetryMetricBody::CarrierTelemetryMetricBody,

	Validate_Telemetry_Metric
);

/// Canonical telemetry metric Container row alias.
pub type TelemetryMetricRow = ::Carrier::Container<TelemetryMetricKind>;

/// Projects one telemetry metric row onto the canonical Container measure.
pub fn Metric_Measure(
	Metric: &TelemetryMetricRow,
) -> ::Carrier::ContainerMeasure {

	let mut Measure = ::Carrier::ContainerMeasure::New();

	Measure.Count = Metric.Body.Count;

	Measure.Weight = ::Carrier::ContainerWeight::New(Metric.Body.Count.Value());

	Measure.Support_Score = ::Carrier::ContainerScore::New(0.0, Measure.Weight);

	Measure
}
