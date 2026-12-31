//! # Lexical::Test::Carrier: declaration block row behavior

#[test]
fn Block_Row_Is_Canonical_Container() {
	let Row = Lexical::Carrier::BlockKind::Row_Of(
		String::from("block/test"),
		Lexical::Carrier::BlockBody::CarrierBlockBody {
			Local: false,
			Name: None,
			Entries: 1,
			Provenance: String::from("test"),
		},
	);

	assert!(Row.Validate().is_ok());

	assert_eq!(Row.Body.Entries, 1);
}

use Carrier::ContainerRow;
