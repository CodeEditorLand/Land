//! # Spatial::Test::Cell::Address::Parse_Key_Refuses_Non_Canonical_Uppercase_Hex: canonical keys only

#[test]
fn Fn() {

	assert!(Parse_Key("0c00000000000000").is_ok());

	// `Key` always renders lowercase hex; an uppercase spelling is not the
	// canonical key and must not parse, validate or survive `Cover`.
	assert!(Parse_Key("0C00000000000000").is_err());

	assert!(Parse_Key("0c0000000000000A").is_err());

	assert!(Validate_Path("0c00000000000000>0C00000000000000").is_err());

	assert!(Validate_Region("0c00000000000000,0C00000000000000").is_err());

	assert_eq!(
		Cover(&[
			String::from("0c00000000000000"),

			String::from("0C00000000000000"),
		]),

		String::from("0c00000000000000")
	);
}

use Spatial::Cell::{
	Address::Parse_Key::Fn as Parse_Key,
	Region::{
		Cover::Fn as Cover,
		Validate_Path::Fn as Validate_Path,
		Validate_Region::Fn as Validate_Region,
	},
};
