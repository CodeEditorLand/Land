//! # Spatial::Test::Carrier: spatial cell row behavior

#[test]
fn Cell_Row_Round_Trips_Key() {

	let Row = Spatial::Carrier::Cell_From(1);

	assert!(Row.Validate().is_ok());

	assert_eq!(Row.Body.Key.len(), 16);

	let Parsed = Spatial::Carrier::Cell_From_Key(&Row.Body.Key)
		.expect("cell key parses");

	assert_eq!(Parsed.Body.ID, 1);
}
