//! # Factory::Test::Carrier: declaration row behavior

#[test]
fn Declaration_Row_Is_Canonical_Container() {

	let Row = Factory::Declaration::New(
		String::from("shape"),

		String::from("X"),

		Vec::new(),
	);

	assert!(Row.Validate().is_ok());

	assert_eq!(Row.Body.Kind, "shape");

	assert_eq!(Row.Body.Name, "X");
}
