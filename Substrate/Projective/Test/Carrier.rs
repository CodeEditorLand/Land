//! # Projective::Test::Carrier: projection and render cell row behavior

#[test]
fn Projection_And_Cell_Rows_Are_Canonical() {

	let Projection = Projective::Carrier::Projection_From(
		"Element/Common",

		"File.rs",

		"text",
	);

	assert!(Projection.Validate().is_ok());

	assert_eq!(Projection.Body.File, "File.rs");

	assert!(!Projection.Body.Digest.is_empty());

	let Cell = Projective::Render::Cell::Code(String::from("x"));

	assert!(Cell.Validate().is_ok());

	assert!(Cell.Body.Is_Code);

	assert_eq!(Cell.Body.Text, "x");
}
