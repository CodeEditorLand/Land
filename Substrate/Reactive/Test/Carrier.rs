//! # Reactive::Test::Carrier: schedule row and range behavior

#[test]
fn Schedule_Row_Projects_Typed_Range() {

	let Row = Reactive::Carrier::Schedule_From("Every:30");

	assert!(Row.Validate().is_ok());

	let Range =
		Reactive::Carrier::Schedule_Range(&Row).expect("interval range");

	assert_eq!(Range.Start, Carrier::ContainerCount::Zero());

	assert_eq!(Range.End, Carrier::ContainerCount::New(30));

	assert!(Reactive::Carrier::Schedule_Is_Due(&Row, "2026-01-01T00:00:00Z"));
}
