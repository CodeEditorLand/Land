//! # Console::Test::Carrier: telemetry metric row and measure behavior

#[test]
fn Metric_Row_Projects_Container_Measure() {

	let Row = Console::Carrier::TelemetryMetricKind::Row_Of(
		String::from("metric:1"),

		Console::Carrier::TelemetryMetricBody::CarrierTelemetryMetricBody {
			Name: String::from("m"),
			Tier: String::from("t"),
			Count: Carrier::ContainerCount::New(2),
			Sum: 1.0,
			Attributes: Vec::new(),
			Provenance: String::from("test"),
		},
	);

	assert!(Row.Validate().is_ok());

	let Measure = Console::Carrier::Metric_Measure(&Row);

	assert_eq!(Measure.Count, Carrier::ContainerCount::New(2));

	assert_eq!(Measure.Weight, Carrier::ContainerWeight::New(2));
}

use Carrier::ContainerRow;
